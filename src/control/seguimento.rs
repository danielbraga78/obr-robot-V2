use crate::control::temporal::Permissao;
use crate::vision::quadro::Envelope;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PerfilSeguimento {
    pub k_erro: f64,
    pub k_angulo: f64,
    pub wz_max: f64,
    pub vx_nominal: f64,
    pub vx_min: f64,
    pub vx_max: f64,
    pub vx_sem_angulo: f64,
    pub vx_lacuna: f64,
    pub variacao_vx_por_s: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comando {
    pub id: u64,
    pub envelope: Envelope,
    pub vx: f64,
    pub wz: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AcaoLogica {
    Bloqueada,
    Stop { parada_id: u64 },
    Movimento(Comando),
}

pub struct Seguidor {
    perfil: Option<PerfilSeguimento>,
    ultimo_id: u64,
    velocidade_atual: f64,
    ultimo_agora_us: Option<u64>,
    instante_rampa_us: Option<u64>,
    terminal: bool,
}

impl Seguidor {
    pub fn novo(perfil: Option<PerfilSeguimento>) -> Self {
        Self {
            perfil,
            ultimo_id: 0,
            velocidade_atual: 0.0,
            ultimo_agora_us: None,
            instante_rampa_us: None,
            terminal: false,
        }
    }

    pub fn perfil_valido(&self) -> bool {
        self.perfil.is_some_and(perfil_valido)
    }

    /// Converte uma permissão temporal não fabricável em ação lógica simulada.
    /// Esta função não transmite, armazena nem repete comandos.
    pub fn decidir(&mut self, agora_us: u64, permissao: &Permissao<'_>) -> AcaoLogica {
        if let Some(parada_id) = permissao.parada_id() {
            self.observar_tempo(agora_us);
            self.zerar_rampa();
            return AcaoLogica::Stop { parada_id };
        }

        if self.terminal || !self.observar_tempo(agora_us) {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        }
        if permissao.is_bloqueada() || !self.perfil_valido() {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        }
        if !permissao.consumir_ativa_no_evento(agora_us) {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        }

        let Some(ativa) = permissao.ativa() else {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        };
        let Some(perfil) = self.perfil else {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        };
        let linha = ativa.linha();
        if !linha.confianca.is_finite()
            || !(0.0..=1.0).contains(&linha.confianca)
            || linha.angulo_graus.is_some_and(|angulo| !angulo.is_finite())
        {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        }

        let parcela_lateral = perfil.k_erro * linha.erro_lateral as f64;
        let parcela_angular = linha
            .angulo_graus
            .map_or(0.0, |angulo| perfil.k_angulo * angulo);
        let wz_bruto = parcela_lateral + parcela_angular;
        if !parcela_lateral.is_finite() || !parcela_angular.is_finite() || !wz_bruto.is_finite() {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        }
        let wz = wz_bruto.clamp(-perfil.wz_max, perfil.wz_max);
        let denominador = 1.0 + wz.abs();
        let alvo_bruto = perfil.vx_nominal * linha.confianca / denominador;
        if !wz.is_finite() || !denominador.is_finite() || !alvo_bruto.is_finite() {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        }

        let mut teto = perfil.vx_max;
        if linha.angulo_graus.is_none() {
            teto = teto.min(perfil.vx_sem_angulo);
        }
        if permissao.lacuna_reduzida() {
            teto = teto.min(perfil.vx_lacuna);
        }
        let alvo = alvo_bruto.min(teto).max(perfil.vx_min);
        if !alvo.is_finite() {
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        }

        let vx = match self.aplicar_rampa(alvo, agora_us, perfil.variacao_vx_por_s) {
            Some(velocidade) => velocidade,
            None => {
                self.zerar_rampa();
                return AcaoLogica::Bloqueada;
            }
        };
        let Some(id) = self.ultimo_id.checked_add(1) else {
            self.terminal = true;
            self.zerar_rampa();
            return AcaoLogica::Bloqueada;
        };
        self.ultimo_id = id;

        AcaoLogica::Movimento(Comando {
            id,
            envelope: ativa.envelope(),
            vx,
            wz,
        })
    }

    fn observar_tempo(&mut self, agora_us: u64) -> bool {
        if self
            .ultimo_agora_us
            .is_some_and(|anterior| agora_us < anterior)
        {
            self.terminal = true;
            return false;
        }
        self.ultimo_agora_us = Some(agora_us);
        true
    }

    fn aplicar_rampa(&mut self, alvo: f64, agora_us: u64, variacao_por_s: f64) -> Option<f64> {
        let Some(instante_anterior) = self.instante_rampa_us else {
            self.instante_rampa_us = Some(agora_us);
            self.velocidade_atual = 0.0;
            return Some(0.0);
        };
        let delta_us = agora_us.checked_sub(instante_anterior)?;
        let delta_s = delta_us as f64 / 1_000_000.0;
        let variacao_maxima = variacao_por_s * delta_s;
        if !delta_s.is_finite() || !variacao_maxima.is_finite() {
            return None;
        }

        let diferenca = alvo - self.velocidade_atual;
        if !diferenca.is_finite() {
            return None;
        }
        let nova_velocidade = if diferenca.abs() <= variacao_maxima {
            alvo
        } else {
            self.velocidade_atual + diferenca.signum() * variacao_maxima
        };
        if !nova_velocidade.is_finite() {
            return None;
        }
        self.velocidade_atual = nova_velocidade;
        self.instante_rampa_us = Some(agora_us);
        Some(nova_velocidade)
    }

    fn zerar_rampa(&mut self) {
        self.velocidade_atual = 0.0;
        self.instante_rampa_us = None;
    }
}

fn perfil_valido(perfil: PerfilSeguimento) -> bool {
    let valores = [
        perfil.k_erro,
        perfil.k_angulo,
        perfil.wz_max,
        perfil.vx_nominal,
        perfil.vx_min,
        perfil.vx_max,
        perfil.vx_sem_angulo,
        perfil.vx_lacuna,
        perfil.variacao_vx_por_s,
    ];
    if valores
        .iter()
        .any(|valor| !valor.is_finite() || *valor < 0.0)
    {
        return false;
    }
    perfil.wz_max <= 1.0
        && perfil.vx_max <= 1.0
        && perfil.vx_min <= perfil.vx_nominal
        && perfil.vx_nominal <= perfil.vx_max
        && perfil.vx_min <= perfil.vx_sem_angulo
        && perfil.vx_sem_angulo <= perfil.vx_max
        && perfil.vx_min <= perfil.vx_lacuna
        && perfil.vx_lacuna <= perfil.vx_max
}

#[cfg(test)]
mod tests {
    use super::{AcaoLogica, PerfilSeguimento, Seguidor};
    use crate::control::fila::{EntradaObservacao, FilaObservacoes};
    use crate::control::temporal::{
        AutorizacaoSimulada, ContextoEvento, ControladorTemporal, EventoLacuna, PerfilTemporal,
    };
    use crate::vision::observacao::{DominioGeometria, LinhaValida, Payload};
    use crate::vision::preparacao::Roi;
    use crate::vision::quadro::{Envelope, EpocaFonte};

    fn perfil_temporal() -> PerfilTemporal {
        PerfilTemporal {
            dominio: DominioGeometria {
                largura: 2,
                altura: 2,
                roi: Roi {
                    x0: 0,
                    y0: 0,
                    largura: 2,
                    altura: 2,
                },
                y_ref: 0,
            },
            limiar_confianca: 0.5,
            idade_maxima_us: 200_000,
        }
    }

    fn contexto(agora_us: u64) -> ContextoEvento {
        ContextoEvento {
            agora_us,
            ativar_fonte: None,
            link_operacional: true,
            autorizacao: AutorizacaoSimulada::Revogada,
            parada_tratada: None,
            falha_local: false,
            configuracao_seguimento_valida: true,
            lacuna: EventoLacuna::Nenhum,
        }
    }

    #[test]
    fn id_esgotado_bloqueia_sem_emitir_comando() {
        let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
        let mut fila = FilaObservacoes::nova(1);
        let epoca = EpocaFonte(31);
        let mut ativacao = contexto(1_000);
        ativacao.ativar_fonte = Some(epoca);
        let parada_id = {
            let primeiro = controlador.evento(ativacao, &mut fila);
            primeiro.permissao.parada_id().expect("STOP inicial")
        };

        fila.publicar(EntradaObservacao {
            envelope: Some(Envelope {
                epoca_fonte: epoca,
                timestamp_captura_us: 1_500,
            }),
            dominio_comparavel: true,
            payload: Payload::Valida(LinhaValida {
                x_centroide: 1.0,
                y_ref: 0,
                erro_lateral: 0,
                confianca: 0.5,
                angulo_graus: None,
            }),
        })
        .expect("a fila de teste tem capacidade");
        let mut rearme = contexto(2_000);
        rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id };
        rearme.parada_tratada = Some(parada_id);
        let permissao = controlador.evento(rearme, &mut fila).permissao;
        assert!(permissao.ativa().is_some());

        let mut seguidor = Seguidor::novo(Some(PerfilSeguimento {
            k_erro: 0.01,
            k_angulo: 0.005,
            wz_max: 1.0,
            vx_nominal: 0.5,
            vx_min: 0.0,
            vx_max: 0.5,
            vx_sem_angulo: 0.2,
            vx_lacuna: 0.1,
            variacao_vx_por_s: 2.0,
        }));
        seguidor.ultimo_id = u64::MAX;

        assert_eq!(seguidor.decidir(2_000, &permissao), AcaoLogica::Bloqueada);
        assert!(seguidor.terminal);
        assert_eq!(seguidor.velocidade_atual, 0.0);
    }
}
