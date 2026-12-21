#[path = "../fixtures/clock_2c.rs"]
mod clock_2c;

use std::collections::{HashSet, VecDeque};

use clock_2c::MonotonicClock;
use obr_robot::control::fila::{EntradaObservacao, ErroFila, FilaObservacoes};
use obr_robot::control::seguimento::{AcaoLogica, PerfilSeguimento, Seguidor};
use obr_robot::control::temporal::{
    ContextoEvento, ControladorTemporal, EstadoTemporal, PerfilTemporal,
};
use obr_robot::vision::observacao::Observacao;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoFonteSimulada {
    /// Ainda não há item para consumir; não equivale a uma observação `Ausente`.
    Aguardando,
    /// A fonte terminou. O evento bloqueia sem fabricar payload de observação.
    Fim,
    /// A fonte falhou. O evento bloqueia sem fabricar payload de observação.
    Erro,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegistroSimulado {
    pub agora_us: u64,
    pub estado: EstadoTemporal,
    /// Ação calculada antes da tentativa de coleta simulada.
    pub acao_calculada: AcaoLogica,
    /// Ação final observada depois de eventual bloqueio pós-cálculo.
    pub acao: AcaoLogica,
    /// Ação aceita somente pelo coletor em memória; não é ACK nem t_zero.
    pub entregue: bool,
}

/// Composição desktop dos contratos temporais e do seguidor, sem transporte
/// físico, codec ou geração de observações a partir de quadros.
pub struct Simulacao {
    fila: FilaObservacoes,
    controlador: ControladorTemporal,
    seguidor: Seguidor,
    relogio: MonotonicClock,
    registros: Vec<RegistroSimulado>,
    falha_envio: bool,
    falha_fila_pendente: bool,
    pendencias: VecDeque<AcaoLogica>,
    ids_coletados: HashSet<u64>,
}

impl Simulacao {
    pub fn nova(
        temporal: Option<PerfilTemporal>,
        seguimento: Option<PerfilSeguimento>,
        capacidade: usize,
    ) -> Self {
        Self {
            fila: FilaObservacoes::nova(capacidade),
            controlador: ControladorTemporal::novo(temporal),
            seguidor: Seguidor::novo(seguimento),
            relogio: MonotonicClock::novo(),
            registros: Vec::new(),
            falha_envio: false,
            falha_fila_pendente: false,
            pendencias: VecDeque::new(),
            ids_coletados: HashSet::new(),
        }
    }

    /// Publica fielmente o envelope e payload já sintetizados para T6.
    pub fn publicar(&mut self, observacao: Observacao) -> Result<u64, ErroFila> {
        let resultado = self.fila.publicar(EntradaObservacao {
            envelope: Some(observacao.envelope),
            dominio_comparavel: true,
            payload: observacao.payload,
        });
        if resultado.is_err() {
            self.falha_fila_pendente = true;
        }
        resultado
    }

    /// Injeta recusa persistente na fronteira do coletor em memória.
    /// A decisão Movement é calculada primeiro; se recusada, ela fica como
    /// pendência fake e o mesmo evento temporal é finalizado por `bloquear_falha`.
    pub fn definir_falha_envio(&mut self, falhar: bool) {
        self.falha_envio = falhar;
    }

    pub fn registros(&self) -> &[RegistroSimulado] {
        &self.registros
    }

    /// Itera sobre as ações fake que o coletor recusou; não representa fila de
    /// transporte nem implica que uma mensagem real foi emitida.
    pub fn pendencias(&self) -> impl Iterator<Item = AcaoLogica> + '_ {
        self.pendencias.iter().copied()
    }

    /// Uma ação antiga só poderia ser coletada se fosse a ação Movement atual,
    /// apta e ainda não coletada. Em particular, STOP/reconexão invalida ações
    /// retidas. A tentativa consome a pendência, inclusive quando recusada.
    pub fn tentar_reapresentar(&mut self, acao: AcaoLogica) -> bool {
        let Some(id) = id_movimento(acao) else {
            return false;
        };
        let Some(indice) = self
            .pendencias
            .iter()
            .position(|pendente| id_movimento(*pendente) == Some(id))
        else {
            return false;
        };
        let elegivel = !self.falha_envio
            && !self.ids_coletados.contains(&id)
            && self.registros.last().is_some_and(|registro| {
                !registro.estado.stop_pendente
                    && registro.entregue
                    && registro.acao == acao
                    && matches!(registro.acao, AcaoLogica::Movimento(_))
            });
        self.pendencias.remove(indice);
        if elegivel {
            self.ids_coletados.insert(id);
        }
        elegivel
    }

    /// Evento com estado explícito da fonte. `Aguardando` não cria `Ausente`;
    /// fim/erro são falhas locais conservadoras e não avançam M por si sós.
    pub fn evento_fonte(
        &mut self,
        mut contexto: ContextoEvento,
        estado_fonte: EstadoFonteSimulada,
    ) -> AcaoLogica {
        if matches!(
            estado_fonte,
            EstadoFonteSimulada::Fim | EstadoFonteSimulada::Erro
        ) {
            contexto.falha_local = true;
        }
        self.processar_evento(contexto)
    }

    /// Evento temporal sem nova informação da fonte, equivalente a Aguardando.
    pub fn evento(&mut self, contexto: ContextoEvento) -> AcaoLogica {
        self.evento_fonte(contexto, EstadoFonteSimulada::Aguardando)
    }

    fn processar_evento(&mut self, mut contexto: ContextoEvento) -> AcaoLogica {
        // Não avança tempo por conta própria. Uma regressão deixa o relógio no
        // valor anterior; o controlador T6 recebe o valor solicitado e bloqueia.
        let _ = self.relogio.definir(contexto.agora_us);

        contexto.configuracao_seguimento_valida &= self.seguidor.perfil_valido();
        if self.falha_fila_pendente {
            contexto.falha_local = true;
        }
        self.falha_fila_pendente = false;

        let (mut estado, permissao_apta, acao_calculada) = {
            let resultado = self.controlador.evento(contexto, &mut self.fila);
            let estado = resultado.estado;
            let permissao_apta = resultado.permissao.ativa().is_some();
            let acao_calculada = self
                .seguidor
                .decidir(contexto.agora_us, &resultado.permissao);
            (estado, permissao_apta, acao_calculada)
        };
        let mut acao = acao_calculada;

        // Falha numérica em T7 após uma permissão apta: finaliza o evento
        // corrente com STOP sem drenar FIFO nem reexecutar rearme.
        if permissao_apta && acao == AcaoLogica::Bloqueada {
            let falha = self.controlador.bloquear_falha(contexto.agora_us);
            estado = falha.estado;
            acao = self.seguidor.decidir(contexto.agora_us, &falha.permissao);
        }

        // A coleta é posterior ao cálculo. A recusa de um Movement retém uma
        // cópia apenas para testar replay e força STOP no mesmo evento lógico.
        if self.falha_envio
            && let AcaoLogica::Movimento(comando) = acao
        {
            let pendente = AcaoLogica::Movimento(comando);
            if !self
                .pendencias
                .iter()
                .any(|acao| id_movimento(*acao) == Some(comando.id))
            {
                self.pendencias.push_back(pendente);
            }
            let falha = self.controlador.bloquear_falha(contexto.agora_us);
            estado = falha.estado;
            acao = self.seguidor.decidir(contexto.agora_us, &falha.permissao);
        }

        let entregue = self.coletar(acao, estado);
        self.registros.push(RegistroSimulado {
            agora_us: contexto.agora_us,
            estado,
            acao_calculada,
            acao,
            entregue,
        });
        acao
    }

    fn coletar(&mut self, acao: AcaoLogica, estado: EstadoTemporal) -> bool {
        if self.falha_envio {
            return false;
        }
        match acao {
            AcaoLogica::Bloqueada => false,
            AcaoLogica::Stop { .. } => true,
            AcaoLogica::Movimento(comando) => {
                !estado.stop_pendente && self.ids_coletados.insert(comando.id)
            }
        }
    }
}

fn id_movimento(acao: AcaoLogica) -> Option<u64> {
    match acao {
        AcaoLogica::Movimento(comando) => Some(comando.id),
        AcaoLogica::Bloqueada | AcaoLogica::Stop { .. } => None,
    }
}
