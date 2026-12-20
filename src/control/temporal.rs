use std::cell::Cell;
use std::collections::HashSet;
use std::marker::PhantomData;

use crate::control::fila::{EntradaObservacao, FilaObservacoes};
use crate::vision::observacao::{DominioGeometria, LinhaValida, Payload, validar_linha};
use crate::vision::preparacao::Roi;
use crate::vision::quadro::{Envelope, EpocaFonte};

const JANELA_LACUNA_US: u64 = 100_000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PerfilTemporal {
    pub dominio: DominioGeometria,
    pub limiar_confianca: f64,
    pub idade_maxima_us: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutorizacaoSimulada {
    Revogada,
    Concedida { parada_id: u64 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoLacuna {
    Nenhum,
    Inicio,
    Encerrar,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContextoEvento {
    pub agora_us: u64,
    pub ativar_fonte: Option<EpocaFonte>,
    pub link_operacional: bool,
    pub autorizacao: AutorizacaoSimulada,
    pub parada_tratada: Option<u64>,
    pub falha_local: bool,
    pub configuracao_seguimento_valida: bool,
    pub lacuna: EventoLacuna,
}

/// Observação validada e aceita pelo controlador temporal.
///
/// Os dados são somente leitura fora deste módulo; não há construtor público.
/// ```compile_fail
/// use obr_robot::control::temporal::Ativa;
/// use obr_robot::vision::quadro::Envelope;
/// use obr_robot::vision::observacao::LinhaValida;
/// let forjada = Ativa {
///     envelope: todo!(),
///     linha: todo!(),
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ativa {
    envelope: Envelope,
    linha: LinhaValida,
}

impl Ativa {
    /// Retorna uma cópia do envelope temporal aceito.
    pub fn envelope(&self) -> Envelope {
        self.envelope
    }

    /// Retorna uma cópia da linha validada.
    pub fn linha(&self) -> LinhaValida {
        self.linha
    }
}

#[derive(Debug, PartialEq)]
enum EstadoPermissao {
    Bloqueada,
    Stop { parada_id: u64 },
    Apta { ativa: Ativa, lacuna_reduzida: bool },
}

/// Capacidade lógica emitida somente pelo controlador temporal.
///
/// Consumidores podem inspecionar a decisão, mas não construir ou adulterar uma
/// permissão apta.
/// ```compile_fail
/// use obr_robot::control::temporal::Permissao;
/// let forjada = Permissao { estado: todo!() };
/// ```
/// ```compile_fail
/// use obr_robot::control::temporal::Permissao;
/// let forjada = Permissao::apta(todo!(), false, 1_000);
/// ```
/// ```compile_fail
/// use obr_robot::control::fila::{EntradaObservacao, FilaObservacoes};
/// use obr_robot::control::temporal::{
///     AutorizacaoSimulada, ContextoEvento, ControladorTemporal, EventoLacuna,
///     PerfilTemporal,
/// };
/// use obr_robot::vision::observacao::{DominioGeometria, LinhaValida, Payload};
/// use obr_robot::vision::preparacao::Roi;
/// use obr_robot::vision::quadro::{Envelope, EpocaFonte};
///
/// fn contexto(agora_us: u64) -> ContextoEvento {
///     ContextoEvento {
///         agora_us,
///         ativar_fonte: None,
///         link_operacional: true,
///         autorizacao: AutorizacaoSimulada::Revogada,
///         parada_tratada: None,
///         falha_local: false,
///         configuracao_seguimento_valida: true,
///         lacuna: EventoLacuna::Nenhum,
///     }
/// }
/// let epoca = EpocaFonte(1);
/// let mut controlador = ControladorTemporal::novo(Some(PerfilTemporal {
///     dominio: DominioGeometria {
///         largura: 640,
///         altura: 480,
///         roi: Roi { x0: 100, y0: 200, largura: 440, altura: 280 },
///         y_ref: 400,
///     },
///     limiar_confianca: 0.5,
///     idade_maxima_us: 200_000,
/// }));
/// let mut fila = FilaObservacoes::nova(4);
/// let mut ativacao = contexto(900_000);
/// ativacao.ativar_fonte = Some(epoca);
/// let parada = controlador.evento(ativacao, &mut fila);
/// drop(parada);
/// fila.publicar(EntradaObservacao {
///     envelope: Some(Envelope { epoca_fonte: epoca, timestamp_captura_us: 1_000_000 }),
///     dominio_comparavel: true,
///     payload: Payload::Valida(LinhaValida {
///         x_centroide: 360.0,
///         y_ref: 400,
///         erro_lateral: 40,
///         confianca: 0.5,
///         angulo_graus: None,
///     }),
/// }).unwrap();
/// let mut rearme = contexto(1_000_000);
/// rearme.parada_tratada = Some(1);
/// rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
/// let apta_antiga = controlador.evento(rearme, &mut fila);
/// let token_retido = apta_antiga.permissao;
/// let mut perda = contexto(1_000_001);
/// perda.link_operacional = false;
/// let _stop = controlador.evento(perda, &mut fila);
/// let _reuso = token_retido.ativa();
/// ```
#[derive(Debug, PartialEq)]
pub struct Permissao<'controlador> {
    estado: EstadoPermissao,
    evento_us: u64,
    decisao_consumida: Cell<bool>,
    _controle_exclusivo: PhantomData<&'controlador mut ControladorTemporal>,
}

impl<'controlador> Permissao<'controlador> {
    fn bloqueada(evento_us: u64) -> Self {
        Self {
            estado: EstadoPermissao::Bloqueada,
            evento_us,
            decisao_consumida: Cell::new(false),
            _controle_exclusivo: PhantomData,
        }
    }

    fn stop(parada_id: u64, evento_us: u64) -> Self {
        Self {
            estado: EstadoPermissao::Stop { parada_id },
            evento_us,
            decisao_consumida: Cell::new(false),
            _controle_exclusivo: PhantomData,
        }
    }

    fn apta(ativa: Ativa, lacuna_reduzida: bool, evento_us: u64) -> Self {
        Self {
            estado: EstadoPermissao::Apta {
                ativa,
                lacuna_reduzida,
            },
            evento_us,
            decisao_consumida: Cell::new(false),
            _controle_exclusivo: PhantomData,
        }
    }

    /// Instante lógico exato do evento que produziu esta permissão.
    pub fn evento_us(&self) -> u64 {
        self.evento_us
    }

    /// Consome, no máximo uma vez, a decisão apta e somente no instante emissor.
    pub(crate) fn consumir_ativa_no_evento(&self, agora_us: u64) -> bool {
        if self.evento_us != agora_us || !matches!(&self.estado, EstadoPermissao::Apta { .. }) {
            return false;
        }
        !self.decisao_consumida.replace(true)
    }

    /// Informa se a decisão está `Bloqueada`, distinta de STOP pendente e apta.
    pub fn is_bloqueada(&self) -> bool {
        matches!(&self.estado, EstadoPermissao::Bloqueada)
    }

    /// Retorna o identificador quando a decisão é STOP; caso contrário, `None`.
    pub fn parada_id(&self) -> Option<u64> {
        match &self.estado {
            EstadoPermissao::Stop { parada_id } => Some(*parada_id),
            _ => None,
        }
    }

    /// Retorna a observação aceita apenas quando a permissão está apta.
    pub fn ativa(&self) -> Option<&Ativa> {
        match &self.estado {
            EstadoPermissao::Apta { ativa, .. } => Some(ativa),
            _ => None,
        }
    }

    /// Informa se a permissão apta exige o teto reduzido de lacuna.
    pub fn lacuna_reduzida(&self) -> bool {
        matches!(
            &self.estado,
            EstadoPermissao::Apta {
                lacuna_reduzida: true,
                ..
            }
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EstadoTemporal {
    pub epoca: Option<EpocaFonte>,
    pub marcador: Option<u64>,
    pub ativa: Option<Ativa>,
    pub parada_id: u64,
    pub stop_pendente: bool,
    pub bloqueio_desde_us: Option<u64>,
}

/// Resultado de um evento; a permissão mantém emprestado o controlador até ser descartada.
#[derive(Debug, PartialEq)]
pub struct ResultadoTemporal<'controlador> {
    pub permissao: Permissao<'controlador>,
    pub estado: EstadoTemporal,
}

pub struct ControladorTemporal {
    perfil: Option<PerfilTemporal>,
    estado: EstadoTemporal,
    epocas_usadas: HashSet<u64>,
    ultimo_agora_us: Option<u64>,
    indice_evento: u64,
    evento_da_parada: Option<u64>,
    lacuna_desde_us: Option<u64>,
    captura_apos_bloqueio: bool,
    terminal: bool,
    bloqueado_neste_evento: bool,
    perfil_alterado_pendente: bool,
    ultimo_link_operacional: Option<bool>,
    ultima_falha_local: bool,
    ultima_autorizacao: Option<AutorizacaoSimulada>,
}

impl ControladorTemporal {
    pub fn novo(perfil: Option<PerfilTemporal>) -> Self {
        Self {
            perfil,
            estado: EstadoTemporal {
                epoca: None,
                marcador: None,
                ativa: None,
                parada_id: 0,
                stop_pendente: false,
                bloqueio_desde_us: None,
            },
            epocas_usadas: HashSet::new(),
            ultimo_agora_us: None,
            indice_evento: 0,
            evento_da_parada: None,
            lacuna_desde_us: None,
            captura_apos_bloqueio: false,
            terminal: false,
            bloqueado_neste_evento: false,
            perfil_alterado_pendente: false,
            ultimo_link_operacional: None,
            ultima_falha_local: false,
            ultima_autorizacao: None,
        }
    }

    /// Define o perfil; uma alteração revoga a ativa e pede STOP no próximo evento.
    /// A troca preserva o marcador temporal M.
    pub fn definir_perfil(&mut self, perfil: Option<PerfilTemporal>) {
        if self.perfil != perfil {
            self.perfil = perfil;
            self.estado.ativa = None;
            self.perfil_alterado_pendente = true;
        }
    }

    /// Processa um evento e empresta o controlador no resultado.
    /// Descarte a permissão antes de chamar outro evento ou mutar o controlador.
    pub fn evento<'controlador>(
        &'controlador mut self,
        contexto: ContextoEvento,
        fila: &mut FilaObservacoes,
    ) -> ResultadoTemporal<'controlador> {
        if self.terminal {
            return self.resultado(Permissao::bloqueada(contexto.agora_us));
        }
        if self
            .ultimo_agora_us
            .is_some_and(|anterior| contexto.agora_us < anterior)
        {
            self.falha_terminal(contexto.agora_us);
            return self.resultado(Permissao::bloqueada(contexto.agora_us));
        }
        self.ultimo_agora_us = Some(contexto.agora_us);
        let Some(indice_evento) = self.indice_evento.checked_add(1) else {
            self.falha_terminal(contexto.agora_us);
            return self.resultado(Permissao::bloqueada(contexto.agora_us));
        };
        self.indice_evento = indice_evento;
        self.bloqueado_neste_evento = false;

        let queda_link_nova =
            !contexto.link_operacional && self.ultimo_link_operacional != Some(false);
        let falha_local_nova = contexto.falha_local && !self.ultima_falha_local;
        let revogacao_nova = contexto.autorizacao == AutorizacaoSimulada::Revogada
            && self.ultima_autorizacao != Some(AutorizacaoSimulada::Revogada);
        self.ultimo_link_operacional = Some(contexto.link_operacional);
        self.ultima_falha_local = contexto.falha_local;
        self.ultima_autorizacao = Some(contexto.autorizacao);

        if self.perfil_alterado_pendente {
            self.perfil_alterado_pendente = false;
            self.estado.ativa = None;
            self.registrar_bloqueio_relevante(contexto.agora_us);
        }

        let perfil_valido = self.perfil.is_some_and(perfil_valido);
        let configuracao_valida = perfil_valido && contexto.configuracao_seguimento_valida;
        if !configuracao_valida {
            self.estado.ativa = None;
            self.solicitar_stop(contexto.agora_us);
        }

        if let Some(epoca) = contexto.ativar_fonte {
            if !self.epocas_usadas.insert(epoca.0) {
                self.estado.ativa = None;
                fila.limpar();
                self.falha_terminal(contexto.agora_us);
                return self.resultado(Permissao::bloqueada(contexto.agora_us));
            }
            self.estado.epoca = Some(epoca);
            self.estado.marcador = None;
            self.estado.ativa = None;
            self.captura_apos_bloqueio = false;
            self.lacuna_desde_us = None;
            fila.limpar();
            self.registrar_bloqueio_relevante(contexto.agora_us);
        }

        if self.ativa_expirada(contexto.agora_us) {
            self.estado.ativa = None;
            self.registrar_bloqueio_relevante(contexto.agora_us);
        }
        if queda_link_nova || falha_local_nova || revogacao_nova {
            self.registrar_bloqueio_relevante(contexto.agora_us);
        }
        if !contexto.link_operacional
            || contexto.falha_local
            || contexto.autorizacao == AutorizacaoSimulada::Revogada
        {
            // Coalesce persistent blocking conditions without moving the latest
            // interruption boundary on every event.
            self.solicitar_stop(contexto.agora_us);
        }

        if contexto.lacuna == EventoLacuna::Inicio && self.lacuna_desde_us.is_none() {
            self.lacuna_desde_us = Some(contexto.agora_us);
        }
        let janela_lacuna_aberta = self.lacuna_desde_us.is_some_and(|inicio| {
            contexto
                .agora_us
                .checked_sub(inicio)
                .is_some_and(|duracao| duracao <= JANELA_LACUNA_US)
        });
        let lacuna_venceu = self.lacuna_desde_us.is_some() && !janela_lacuna_aberta;
        if lacuna_venceu {
            self.solicitar_stop(contexto.agora_us);
        }
        if contexto.lacuna == EventoLacuna::Encerrar {
            self.lacuna_desde_us = None;
        }

        // O lote é cortado uma vez, depois das transições temporais prévias.
        let lote = fila.retirar_lote();
        let mut valida_aceita_neste_evento = false;
        for entrega in lote {
            if !configuracao_valida || self.terminal {
                continue;
            }
            let Some(envelope) = entrega.entrada.envelope else {
                continue;
            };
            if !entrega.entrada.dominio_comparavel
                || self.estado.epoca != Some(envelope.epoca_fonte)
                || envelope.timestamp_captura_us > contexto.agora_us
            {
                continue;
            }
            if self
                .estado
                .marcador
                .is_some_and(|marcador| envelope.timestamp_captura_us <= marcador)
            {
                continue;
            }
            let Some(idade_us) = contexto.agora_us.checked_sub(envelope.timestamp_captura_us)
            else {
                continue;
            };
            let Some(perfil) = self.perfil else {
                continue;
            };
            if idade_us >= perfil.idade_maxima_us {
                continue;
            }

            // Elegibilidade temporal precede qualquer inspeção do payload.
            self.estado.marcador = Some(envelope.timestamp_captura_us);
            match validar_payload(entrega.entrada, perfil) {
                Some(linha) => {
                    self.estado.ativa = Some(Ativa { envelope, linha });
                    valida_aceita_neste_evento = true;
                    if self.estado.stop_pendente
                        && self
                            .evento_da_parada
                            .is_some_and(|evento| self.indice_evento > evento)
                        && self
                            .estado
                            .bloqueio_desde_us
                            .is_some_and(|desde| envelope.timestamp_captura_us > desde)
                    {
                        self.captura_apos_bloqueio = true;
                    }
                }
                None => {
                    self.estado.ativa = None;
                    self.registrar_bloqueio_relevante(contexto.agora_us);
                }
            }
        }

        if janela_lacuna_aberta && !valida_aceita_neste_evento {
            self.solicitar_stop(contexto.agora_us);
        }

        let autorizacao_atual = contexto.autorizacao
            == AutorizacaoSimulada::Concedida {
                parada_id: self.estado.parada_id,
            };
        if !self.estado.stop_pendente && !autorizacao_atual {
            self.solicitar_stop(contexto.agora_us);
        }

        if self.estado.stop_pendente
            && !self.bloqueado_neste_evento
            && contexto.link_operacional
            && contexto.parada_tratada == Some(self.estado.parada_id)
            && contexto.autorizacao
                == (AutorizacaoSimulada::Concedida {
                    parada_id: self.estado.parada_id,
                })
            && self
                .evento_da_parada
                .is_some_and(|evento| self.indice_evento > evento)
            && self.captura_apos_bloqueio
            && self.ativa_fresca(contexto.agora_us)
        {
            self.estado.stop_pendente = false;
            self.estado.bloqueio_desde_us = None;
            self.evento_da_parada = None;
            self.captura_apos_bloqueio = false;
        }

        if self.terminal {
            return self.resultado(Permissao::bloqueada(contexto.agora_us));
        }
        if self.estado.stop_pendente {
            return self.resultado(Permissao::stop(self.estado.parada_id, contexto.agora_us));
        }
        if !contexto.link_operacional || !configuracao_valida || !autorizacao_atual {
            self.estado.ativa = None;
            self.solicitar_stop(contexto.agora_us);
            return self.resultado(Permissao::stop(self.estado.parada_id, contexto.agora_us));
        }
        let Some(ativa) = self.estado.ativa else {
            self.solicitar_stop(contexto.agora_us);
            return self.resultado(Permissao::stop(self.estado.parada_id, contexto.agora_us));
        };
        if self.estado.epoca != Some(ativa.envelope.epoca_fonte)
            || !self.ativa_fresca(contexto.agora_us)
        {
            self.estado.ativa = None;
            self.solicitar_stop(contexto.agora_us);
            return self.resultado(Permissao::stop(self.estado.parada_id, contexto.agora_us));
        }

        self.resultado(Permissao::apta(
            ativa,
            janela_lacuna_aberta && valida_aceita_neste_evento,
            contexto.agora_us,
        ))
    }

    /// Finaliza o evento corrente após falha do cálculo de seguimento. Não drena
    /// a fila nem reprocessa confirmação/rearme.
    pub fn bloquear_falha<'controlador>(
        &'controlador mut self,
        agora_us: u64,
    ) -> ResultadoTemporal<'controlador> {
        if self.terminal || self.ultimo_agora_us != Some(agora_us) {
            self.falha_terminal(agora_us);
            return self.resultado(Permissao::bloqueada(agora_us));
        }
        self.estado.ativa = None;
        self.registrar_bloqueio_relevante(agora_us);
        if self.terminal {
            self.resultado(Permissao::bloqueada(agora_us))
        } else {
            self.resultado(Permissao::stop(self.estado.parada_id, agora_us))
        }
    }

    // Uma nova causa enquanto STOP está pendente conserva o ID, mas invalida
    // capturas posteriores à causa anterior. Não chame para condição persistente.
    fn registrar_bloqueio_relevante(&mut self, agora_us: u64) {
        if self.estado.stop_pendente {
            self.estado.bloqueio_desde_us = Some(agora_us);
            self.captura_apos_bloqueio = false;
            self.bloqueado_neste_evento = true;
        } else {
            self.solicitar_stop(agora_us);
        }
    }

    fn solicitar_stop(&mut self, agora_us: u64) {
        self.bloqueado_neste_evento = true;
        if self.estado.stop_pendente {
            return;
        }
        let Some(parada_id) = self.estado.parada_id.checked_add(1) else {
            self.terminal = true;
            self.estado.ativa = None;
            return;
        };
        self.estado.parada_id = parada_id;
        self.estado.stop_pendente = true;
        self.estado.bloqueio_desde_us = Some(agora_us);
        self.evento_da_parada = Some(self.indice_evento);
        self.captura_apos_bloqueio = false;
    }

    fn ativa_expirada(&self, agora_us: u64) -> bool {
        let Some(ativa) = self.estado.ativa else {
            return false;
        };
        let Some(perfil) = self.perfil.filter(|perfil| perfil_valido(*perfil)) else {
            return true;
        };
        let Some(idade) = agora_us.checked_sub(ativa.envelope.timestamp_captura_us) else {
            return true;
        };
        idade >= perfil.idade_maxima_us
    }

    fn ativa_fresca(&self, agora_us: u64) -> bool {
        let (Some(ativa), Some(perfil)) = (self.estado.ativa, self.perfil) else {
            return false;
        };
        let Some(idade) = agora_us.checked_sub(ativa.envelope.timestamp_captura_us) else {
            return false;
        };
        perfil_valido(perfil) && idade < perfil.idade_maxima_us
    }

    fn falha_terminal(&mut self, agora_us: u64) {
        self.terminal = true;
        self.estado.ativa = None;
        self.solicitar_stop(agora_us);
        self.terminal = true;
    }

    fn resultado<'controlador>(
        &'controlador self,
        permissao: Permissao<'controlador>,
    ) -> ResultadoTemporal<'controlador> {
        ResultadoTemporal {
            permissao,
            estado: self.estado,
        }
    }
}

fn perfil_valido(perfil: PerfilTemporal) -> bool {
    if perfil.idade_maxima_us == 0
        || !perfil.limiar_confianca.is_finite()
        || !(0.0..=1.0).contains(&perfil.limiar_confianca)
    {
        return false;
    }
    dominio_valido(perfil.dominio)
}

fn dominio_valido(dominio: DominioGeometria) -> bool {
    let DominioGeometria {
        largura,
        altura,
        roi:
            Roi {
                x0,
                y0,
                largura: roi_largura,
                altura: roi_altura,
            },
        y_ref,
    } = dominio;
    if largura == 0 || altura == 0 || roi_largura == 0 || roi_altura == 0 {
        return false;
    }
    let (Some(x_fim), Some(y_fim)) = (x0.checked_add(roi_largura), y0.checked_add(roi_altura))
    else {
        return false;
    };
    x_fim <= largura && y_fim <= altura && (y0..y_fim).contains(&y_ref)
}

fn validar_payload(entrada: EntradaObservacao, perfil: PerfilTemporal) -> Option<LinhaValida> {
    let Payload::Valida(linha) = entrada.payload else {
        return None;
    };
    validar_linha(&linha, perfil.dominio, perfil.limiar_confianca)
        .ok()
        .map(|()| linha)
}

#[cfg(test)]
mod tests {
    use super::{
        AutorizacaoSimulada, ContextoEvento, ControladorTemporal, EventoLacuna, PerfilTemporal,
    };
    use crate::control::fila::{EntradaObservacao, FilaObservacoes};
    use crate::vision::observacao::{DominioGeometria, Payload};
    use crate::vision::preparacao::Roi;
    use crate::vision::quadro::{Envelope, EpocaFonte};

    fn perfil() -> PerfilTemporal {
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
    fn estouro_de_id_de_parada_e_de_evento_ficam_terminais() {
        let mut controlador = ControladorTemporal::novo(Some(perfil()));
        controlador.estado.parada_id = u64::MAX;
        let mut fila = FilaObservacoes::nova(1);
        let mut ativacao = contexto(1);
        ativacao.ativar_fonte = Some(EpocaFonte(1));
        assert_eq!(
            controlador.evento(ativacao, &mut fila).permissao,
            crate::control::temporal::Permissao::bloqueada(1)
        );
        assert_eq!(
            controlador.evento(contexto(2), &mut fila).permissao,
            crate::control::temporal::Permissao::bloqueada(2)
        );

        let mut outro = ControladorTemporal::novo(Some(perfil()));
        outro.indice_evento = u64::MAX;
        assert_eq!(
            outro.evento(contexto(1), &mut fila).permissao,
            crate::control::temporal::Permissao::bloqueada(1)
        );
        assert!(outro.terminal);
    }

    #[test]
    fn marcador_maximo_nao_e_resetado_por_timestamp_sem_sucessor() {
        let epoca = EpocaFonte(9);
        let mut controlador = ControladorTemporal::novo(Some(perfil()));
        controlador.estado.epoca = Some(epoca);
        controlador.estado.marcador = Some(u64::MAX);
        controlador.estado.parada_id = 1;
        controlador.estado.stop_pendente = true;
        controlador.estado.bloqueio_desde_us = Some(0);
        controlador.evento_da_parada = Some(0);
        let mut fila = FilaObservacoes::nova(2);
        for captura in [u64::MAX - 1, u64::MAX] {
            fila.publicar(EntradaObservacao {
                envelope: Some(Envelope {
                    epoca_fonte: epoca,
                    timestamp_captura_us: captura,
                }),
                dominio_comparavel: true,
                payload: Payload::Ausente,
            })
            .unwrap();
        }

        let resultado = controlador.evento(contexto(u64::MAX), &mut fila);
        assert_eq!(resultado.estado.marcador, Some(u64::MAX));
        assert_eq!(resultado.permissao.parada_id(), Some(1));
    }
}
