//! Oráculo de referência C7, restrito a fixtures e sem vínculo com runtime/hardware.
//! Os eventos são espelhados no trace_2c existente para conservar domínio,
//! timestamps, ordinais e referências causais verificáveis.

#[allow(dead_code)]
#[path = "trace_2c.rs"]
pub mod trace;

use trace::{EstadoObservacao, ResultadoAutorizacao, TraceError, TraceEvent, TraceRegistro};

const DOMINIO_C7: &str = "clock-logico";
const PRAZO_LEASE_US: u64 = 150_000;
const PRAZO_SESSAO_US: u64 = 400_000;
const LIMITE_EMISSAO_C7_US: u64 = 50_000;
const LIMITE_ZERO_C7_US: u64 = 500_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OracleError {
    DominioC7Invalido,
    OrdinalNaoCrescente { atual: u64, solicitado: u64 },
    Trace(TraceError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatoQuadro {
    Gray8,
    Outro,
}

/// Metadados mínimos verificáveis do layout; não afirma validação de parser de produção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuadroEstrutural {
    pub epoca_fonte: String,
    pub timestamp_captura_us: u64,
    pub formato: FormatoQuadro,
    pub largura: u32,
    pub altura: u32,
    pub stride: u32,
    pub canais: u8,
    pub comprimento_dados: u64,
}

impl QuadroEstrutural {
    fn evidencia_valida(&self, instante_captura_us: u64) -> bool {
        if self.epoca_fonte.is_empty() || self.timestamp_captura_us != instante_captura_us {
            return false;
        }
        if self.formato != FormatoQuadro::Gray8
            || self.largura == 0
            || self.altura == 0
            || self.stride < self.largura
            || self.canais != 1
        {
            return false;
        }

        u64::from(self.altura)
            .checked_mul(u64::from(self.stride))
            .is_some_and(|esperado| esperado == self.comprimento_dados)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoObservacaoC7 {
    Ausente,
    Valida,
    Ambigua,
    Invalida { motivo: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoOracleC7 {
    Captura(QuadroEstrutural),
    Entrega,
    Observacao(EstadoObservacaoC7),
    /// Sessão operacional após CONFIRM aceito; Q=1 no perfil de referência.
    ConfirmAceito {
        sid: u64,
        q: u32,
    },
    EnableAceito {
        sid: u64,
        q: u32,
        geracao: u32,
    },
    /// Comando MOVE aceito e amostras lógicas simuladas antes de t0.
    MoveAceito {
        sid: u64,
        q: u32,
        geracao: u32,
        vx: i32,
        wz: i32,
        roda_esquerda: i32,
        roda_direita: i32,
    },
    /// HEARTBEAT atual aceito: renova somente sessão, nunca lease.
    HeartbeatAceito {
        sid: u64,
        q: u32,
    },
    StopSolicitado {
        correlacao: u64,
    },
    StopEmissao {
        correlacao: u64,
    },
    /// Aceitação/execução do comando no modelo; não representa o ACK posterior.
    StopAceite {
        correlacao: u64,
    },
    ZeroLogico {
        vx: i32,
        wz: i32,
    },
    ZeroRodas {
        esquerda: i32,
        direita: i32,
    },
    CorteLocal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtecaoC7 {
    CorteLocal,
    LeaseExpirada,
    SessaoExpirada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoC7 {
    CausalidadeAusenteOuIncorreta,
    QuadroEstruturalInvalido,
    ObservacaoNaoAusente,
    MovimentoInicialNaoDemonstrado,
    CorrelacaoStopDivergente,
    OrdemTemporalInvalida,
    PrazoEmissaoExcedido,
    PrazoZeroRodasExcedido,
    ZeroLogicoNaoDemonstrado,
    ZeroRodasNaoDemonstrado,
    SessaoDivergente,
    SequenciaSessaoInvalida,
    AritmeticaTemporalInrepresentavel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OracleResultado {
    SucessoNominal,
    ProtecaoConcorrente(ProtecaoC7),
    Rejeitado(MotivoC7),
    Indeterminado,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EventoRegistrado {
    evento: EventoOracleC7,
    id: u64,
    timestamp_us: u64,
    ordinal: u64,
    referencias: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistroOracleC7 {
    trace: TraceRegistro,
    eventos: Vec<EventoRegistrado>,
    ultimo_ordinal: Option<u64>,
}

impl Default for RegistroOracleC7 {
    fn default() -> Self {
        Self::novo()
    }
}

impl RegistroOracleC7 {
    pub fn novo() -> Self {
        Self {
            trace: TraceRegistro::novo(),
            eventos: Vec::new(),
            ultimo_ordinal: None,
        }
    }

    /// Espelha evento e metadados no registro append-only 2C.
    pub fn inserir(
        &mut self,
        evento: EventoOracleC7,
        id: u64,
        timestamp_us: u64,
        dominio: &str,
        ordinal: u64,
        referencias: Vec<u64>,
    ) -> Result<(), OracleError> {
        if dominio != DOMINIO_C7 {
            return Err(OracleError::DominioC7Invalido);
        }
        if let Some(atual) = self.ultimo_ordinal
            && ordinal <= atual
        {
            return Err(OracleError::OrdinalNaoCrescente {
                atual,
                solicitado: ordinal,
            });
        }

        self.trace
            .inserir(
                trace_event(&evento),
                id,
                timestamp_us,
                dominio,
                ordinal,
                referencias.clone(),
            )
            .map_err(OracleError::Trace)?;
        self.eventos.push(EventoRegistrado {
            evento,
            id,
            timestamp_us,
            ordinal,
            referencias,
        });
        self.ultimo_ordinal = Some(ordinal);
        Ok(())
    }

    pub fn trace(&self) -> &TraceRegistro {
        &self.trace
    }

    pub fn t0_us(&self) -> Option<u64> {
        let (_, observacao) = self.ausente_elegivel()?;
        Some(observacao.timestamp_us)
    }

    pub fn t_stop_us(&self) -> Option<u64> {
        self.eventos.iter().find_map(|evento| {
            matches!(evento.evento, EventoOracleC7::StopEmissao { .. })
                .then_some(evento.timestamp_us)
        })
    }

    pub fn t_zero_us(&self) -> Option<u64> {
        self.eventos.iter().find_map(|evento| {
            matches!(evento.evento, EventoOracleC7::ZeroRodas { .. }).then_some(evento.timestamp_us)
        })
    }

    /// Classifica somente a fixture de referência C7; ausência de prova nunca passa.
    pub fn validar_c7(&self) -> OracleResultado {
        if self.eventos.is_empty() {
            return OracleResultado::Indeterminado;
        }
        if !self
            .eventos
            .iter()
            .all(|evento| self.trace_metadata_matches(evento))
        {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }
        let confirmacoes = self
            .eventos
            .iter()
            .filter(|evento| matches!(evento.evento, EventoOracleC7::ConfirmAceito { .. }))
            .count();
        if confirmacoes == 0 {
            return OracleResultado::Indeterminado;
        }
        if confirmacoes > 1 {
            return OracleResultado::Rejeitado(MotivoC7::SessaoDivergente);
        }

        let Some((captura, entrega, observacao)) = self.prefixo_visual() else {
            return OracleResultado::Indeterminado;
        };
        let EventoOracleC7::Captura(quadro) = &captura.evento else {
            return OracleResultado::Indeterminado;
        };
        if !quadro.evidencia_valida(captura.timestamp_us) {
            return OracleResultado::Rejeitado(MotivoC7::QuadroEstruturalInvalido);
        }
        let EventoOracleC7::Observacao(EstadoObservacaoC7::Ausente) = &observacao.evento else {
            return OracleResultado::Rejeitado(MotivoC7::ObservacaoNaoAusente);
        };
        if captura.timestamp_us > entrega.timestamp_us
            || entrega.timestamp_us != observacao.timestamp_us
            || !self.referencias_exatas(entrega, &[captura.id])
            || !self.referencias_exatas(observacao, &[entrega.id])
        {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }
        let t0 = observacao.timestamp_us;

        let Some(confirmacao) = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::ConfirmAceito { .. }))
        else {
            return OracleResultado::Indeterminado;
        };
        let EventoOracleC7::ConfirmAceito { sid, q } = confirmacao.evento else {
            unreachable!();
        };
        if sid == 0 || q != 1 {
            return OracleResultado::Rejeitado(MotivoC7::SequenciaSessaoInvalida);
        }

        let movimento = self.eventos.iter().rev().find(|evento| {
            evento.timestamp_us < t0 && matches!(evento.evento, EventoOracleC7::MoveAceito { .. })
        });
        let Some(movimento) = movimento else {
            return OracleResultado::Indeterminado;
        };
        let Some(enable) = self.eventos.iter().rev().find(|evento| {
            evento.ordinal < movimento.ordinal
                && matches!(evento.evento, EventoOracleC7::EnableAceito { .. })
        }) else {
            return OracleResultado::Indeterminado;
        };
        let EventoOracleC7::EnableAceito {
            sid: sid_enable,
            q: q_enable,
            geracao,
        } = enable.evento
        else {
            unreachable!();
        };
        let EventoOracleC7::MoveAceito {
            sid: sid_move,
            q: q_move,
            geracao: geracao_move,
            vx,
            wz,
            roda_esquerda,
            roda_direita,
        } = movimento.evento
        else {
            unreachable!();
        };
        if sid_enable != sid || sid_move != sid {
            return OracleResultado::Rejeitado(MotivoC7::SessaoDivergente);
        }
        if !self.referencias_exatas(enable, &[confirmacao.id])
            || !self.referencias_exatas(movimento, &[enable.id])
        {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }
        if q_enable <= q || q_move <= q_enable || geracao == 0 || geracao_move != geracao {
            return OracleResultado::Rejeitado(MotivoC7::SequenciaSessaoInvalida);
        }
        if (vx == 0 && wz == 0) || roda_esquerda == 0 || roda_direita == 0 {
            return OracleResultado::Rejeitado(MotivoC7::MovimentoInicialNaoDemonstrado);
        }

        let pedido = self.eventos.iter().find(|evento| {
            evento.timestamp_us >= t0
                && matches!(evento.evento, EventoOracleC7::StopSolicitado { .. })
        });
        let emissao = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::StopEmissao { .. }));
        let aceite = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::StopAceite { .. }));
        let zero_logico = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::ZeroLogico { .. }));
        let zero_rodas = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::ZeroRodas { .. }));
        let corte_local = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::CorteLocal));
        let contagens = [
            self.eventos
                .iter()
                .filter(|evento| matches!(evento.evento, EventoOracleC7::StopSolicitado { .. }))
                .count(),
            self.eventos
                .iter()
                .filter(|evento| matches!(evento.evento, EventoOracleC7::StopEmissao { .. }))
                .count(),
            self.eventos
                .iter()
                .filter(|evento| matches!(evento.evento, EventoOracleC7::StopAceite { .. }))
                .count(),
            self.eventos
                .iter()
                .filter(|evento| matches!(evento.evento, EventoOracleC7::ZeroLogico { .. }))
                .count(),
            self.eventos
                .iter()
                .filter(|evento| matches!(evento.evento, EventoOracleC7::ZeroRodas { .. }))
                .count(),
            self.eventos
                .iter()
                .filter(|evento| matches!(evento.evento, EventoOracleC7::CorteLocal))
                .count(),
        ];
        if contagens.iter().any(|quantidade| *quantidade > 1) {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }

        if let Some(pedido) = pedido
            && !self.referencias_exatas(pedido, &[observacao.id])
        {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }
        if let (Some(pedido), Some(emissao)) = (pedido, emissao)
            && (!self.referencias_exatas(emissao, &[pedido.id])
                || stop_correlation(&pedido.evento) != stop_correlation(&emissao.evento)
                || stop_correlation(&pedido.evento) == Some(0))
        {
            return OracleResultado::Rejeitado(MotivoC7::CorrelacaoStopDivergente);
        }
        if let (Some(emissao), Some(aceite)) = (emissao, aceite)
            && (!self.referencias_exatas(aceite, &[emissao.id])
                || stop_correlation(&emissao.evento) != stop_correlation(&aceite.evento)
                || stop_correlation(&emissao.evento) == Some(0))
        {
            return OracleResultado::Rejeitado(MotivoC7::CorrelacaoStopDivergente);
        }
        if let (Some(aceite), Some(zero_logico)) = (aceite, zero_logico)
            && !self.referencias_exatas(zero_logico, &[aceite.id])
        {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }
        if let (Some(zero_logico), Some(zero_rodas)) = (zero_logico, zero_rodas)
            && !self.referencias_exatas(zero_rodas, &[zero_logico.id])
        {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }
        if let Some(corte) = corte_local
            && !self.referencias_exatas(corte, &[movimento.id])
        {
            return OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta);
        }

        let terminal_us = match (aceite, corte_local) {
            (Some(aceite), Some(corte)) => Some(aceite.timestamp_us.min(corte.timestamp_us)),
            (Some(aceite), None) => Some(aceite.timestamp_us),
            (None, Some(corte)) => Some(corte.timestamp_us),
            (None, None) => None,
        };
        let Some(terminal_us) = terminal_us else {
            return OracleResultado::Indeterminado;
        };
        match self.saude_relogios(sid, confirmacao, enable, movimento, t0, terminal_us) {
            Relogios::Saudaveis => {}
            Relogios::Protecao(protecao) => {
                return OracleResultado::ProtecaoConcorrente(protecao);
            }
            Relogios::EvidenciaInvalida(motivo) => {
                return OracleResultado::Rejeitado(motivo);
            }
        }

        if let Some(corte) = corte_local
            && zero_rodas.is_none_or(|zero| {
                (corte.timestamp_us, corte.ordinal) <= (zero.timestamp_us, zero.ordinal)
            })
        {
            // Concorrência conservadora, não prova de que o corte causou o zero:
            // a referência corte -> movimento não demonstra corte -> zero.
            // Em empate de timestamp, o ordinal preserva a ordem do trace.
            // Sem zero demonstrado, também não se confirma a parada nominal.
            return OracleResultado::ProtecaoConcorrente(ProtecaoC7::CorteLocal);
        }

        // Um corte posterior ao zero (inclusive por ordinal no mesmo timestamp)
        // não o invalida retroativamente. Ainda é obrigatório demonstrar toda a
        // cadeia nominal, saídas zero e prazos abaixo; coexistência não basta.
        let (Some(pedido), Some(emissao), Some(aceite), Some(zero_logico), Some(zero_rodas)) =
            (pedido, emissao, aceite, zero_logico, zero_rodas)
        else {
            return OracleResultado::Indeterminado;
        };

        if [pedido, emissao, aceite, zero_logico, zero_rodas]
            .windows(2)
            .any(|par| par[0].timestamp_us > par[1].timestamp_us)
        {
            return OracleResultado::Rejeitado(MotivoC7::OrdemTemporalInvalida);
        }
        if emissao.timestamp_us < t0 {
            return OracleResultado::Rejeitado(MotivoC7::OrdemTemporalInvalida);
        }
        let Some(limite_stop) = t0.checked_add(LIMITE_EMISSAO_C7_US) else {
            return OracleResultado::Rejeitado(MotivoC7::AritmeticaTemporalInrepresentavel);
        };
        if emissao.timestamp_us > limite_stop {
            return OracleResultado::Rejeitado(MotivoC7::PrazoEmissaoExcedido);
        }
        let EventoOracleC7::ZeroLogico { vx, wz } = zero_logico.evento else {
            unreachable!();
        };
        if vx != 0 || wz != 0 {
            return OracleResultado::Rejeitado(MotivoC7::ZeroLogicoNaoDemonstrado);
        }
        let EventoOracleC7::ZeroRodas { esquerda, direita } = zero_rodas.evento else {
            unreachable!();
        };
        if esquerda != 0 || direita != 0 {
            return OracleResultado::Rejeitado(MotivoC7::ZeroRodasNaoDemonstrado);
        }
        let Some(limite_zero) = t0.checked_add(LIMITE_ZERO_C7_US) else {
            return OracleResultado::Rejeitado(MotivoC7::AritmeticaTemporalInrepresentavel);
        };
        if zero_rodas.timestamp_us < emissao.timestamp_us {
            return OracleResultado::Rejeitado(MotivoC7::OrdemTemporalInvalida);
        }
        if zero_rodas.timestamp_us > limite_zero {
            return OracleResultado::Rejeitado(MotivoC7::PrazoZeroRodasExcedido);
        }

        OracleResultado::SucessoNominal
    }

    fn prefixo_visual(&self) -> Option<(&EventoRegistrado, &EventoRegistrado, &EventoRegistrado)> {
        let captura = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::Captura(_)))?;
        let entrega = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::Entrega))?;
        let observacao = self
            .eventos
            .iter()
            .find(|evento| matches!(evento.evento, EventoOracleC7::Observacao(_)))?;
        Some((captura, entrega, observacao))
    }

    fn ausente_elegivel(&self) -> Option<(&EventoRegistrado, &EventoRegistrado)> {
        let (_, entrega, observacao) = self.prefixo_visual()?;
        matches!(
            observacao.evento,
            EventoOracleC7::Observacao(EstadoObservacaoC7::Ausente)
        )
        .then_some((entrega, observacao))
    }

    fn trace_metadata_matches(&self, evento: &EventoRegistrado) -> bool {
        self.trace
            .eventos()
            .iter()
            .find(|entrada| entrada.id() == evento.id)
            .is_some_and(|entrada| {
                entrada.timestamp_us() == evento.timestamp_us
                    && entrada.dominio() == DOMINIO_C7
                    && entrada.ordinal() == evento.ordinal
                    && entrada.referencias() == evento.referencias
                    && entrada.evento() == &trace_event(&evento.evento)
            })
    }

    fn referencias_exatas(&self, evento: &EventoRegistrado, esperadas: &[u64]) -> bool {
        evento.referencias == esperadas
            && self.trace_metadata_matches(evento)
            && self
                .trace
                .eventos()
                .iter()
                .find(|entrada| entrada.id() == evento.id)
                .is_some_and(|entrada| entrada.referencias() == esperadas)
    }

    fn saude_relogios(
        &self,
        sid: u64,
        confirmacao: &EventoRegistrado,
        enable_inicial: &EventoRegistrado,
        movimento: &EventoRegistrado,
        t0: u64,
        terminal_us: u64,
    ) -> Relogios {
        if !self.referencias_exatas(confirmacao, &[]) {
            return Relogios::EvidenciaInvalida(MotivoC7::CausalidadeAusenteOuIncorreta);
        }

        let mut renovacao_sessao_us = confirmacao.timestamp_us;
        let mut ultimo_move_us = None;
        let mut enable_atual: Option<(u64, u32)> = None;
        let mut q_mais_recente = 1;
        for evento in self.eventos.iter().filter(|evento| {
            evento.timestamp_us <= terminal_us
                && evento.ordinal > confirmacao.ordinal
                && matches!(
                    evento.evento,
                    EventoOracleC7::EnableAceito { .. }
                        | EventoOracleC7::MoveAceito { .. }
                        | EventoOracleC7::HeartbeatAceito { .. }
                )
        }) {
            let (sid_evento, q) = match evento.evento {
                EventoOracleC7::EnableAceito { sid, q, .. }
                | EventoOracleC7::MoveAceito { sid, q, .. }
                | EventoOracleC7::HeartbeatAceito { sid, q } => (sid, q),
                _ => unreachable!(),
            };
            if sid_evento != sid {
                return Relogios::EvidenciaInvalida(MotivoC7::SessaoDivergente);
            }
            if q <= q_mais_recente {
                return Relogios::EvidenciaInvalida(MotivoC7::SequenciaSessaoInvalida);
            }
            q_mais_recente = q;

            let Some(idade_sessao) = evento.timestamp_us.checked_sub(renovacao_sessao_us) else {
                return Relogios::EvidenciaInvalida(MotivoC7::OrdemTemporalInvalida);
            };
            if idade_sessao >= PRAZO_SESSAO_US {
                return Relogios::Protecao(ProtecaoC7::SessaoExpirada);
            }

            match evento.evento {
                EventoOracleC7::EnableAceito { geracao, .. } => {
                    if geracao == 0 || !self.referencias_exatas(evento, &[confirmacao.id]) {
                        return Relogios::EvidenciaInvalida(
                            MotivoC7::CausalidadeAusenteOuIncorreta,
                        );
                    }
                    enable_atual = Some((evento.id, geracao));
                }
                EventoOracleC7::HeartbeatAceito { .. } => {
                    if !self.referencias_exatas(evento, &[confirmacao.id]) {
                        return Relogios::EvidenciaInvalida(
                            MotivoC7::CausalidadeAusenteOuIncorreta,
                        );
                    }
                    renovacao_sessao_us = evento.timestamp_us;
                }
                EventoOracleC7::MoveAceito { geracao, .. } => {
                    let Some((enable_id, enable_generation)) = enable_atual else {
                        return Relogios::EvidenciaInvalida(
                            MotivoC7::MovimentoInicialNaoDemonstrado,
                        );
                    };
                    if geracao != enable_generation
                        || !self.referencias_exatas(evento, &[enable_id])
                    {
                        return Relogios::EvidenciaInvalida(
                            MotivoC7::CausalidadeAusenteOuIncorreta,
                        );
                    }
                    if evento.timestamp_us >= t0 {
                        return Relogios::EvidenciaInvalida(
                            MotivoC7::MovimentoInicialNaoDemonstrado,
                        );
                    }
                    if let Some(anterior_us) = ultimo_move_us {
                        let Some(lease_entre_moves) = evento.timestamp_us.checked_sub(anterior_us)
                        else {
                            return Relogios::EvidenciaInvalida(MotivoC7::OrdemTemporalInvalida);
                        };
                        if lease_entre_moves >= PRAZO_LEASE_US {
                            return Relogios::Protecao(ProtecaoC7::LeaseExpirada);
                        }
                    }
                    ultimo_move_us = Some(evento.timestamp_us);
                }
                _ => unreachable!(),
            }
        }

        if ultimo_move_us != Some(movimento.timestamp_us)
            || enable_atual.map(|(id, _)| id) != Some(enable_inicial.id)
        {
            return Relogios::EvidenciaInvalida(MotivoC7::MovimentoInicialNaoDemonstrado);
        }

        let Some(idade_sessao) = terminal_us.checked_sub(renovacao_sessao_us) else {
            return Relogios::EvidenciaInvalida(MotivoC7::OrdemTemporalInvalida);
        };
        if idade_sessao >= PRAZO_SESSAO_US {
            return Relogios::Protecao(ProtecaoC7::SessaoExpirada);
        }

        let Some(idade_lease) = terminal_us.checked_sub(movimento.timestamp_us) else {
            return Relogios::EvidenciaInvalida(MotivoC7::OrdemTemporalInvalida);
        };
        if idade_lease >= PRAZO_LEASE_US {
            return Relogios::Protecao(ProtecaoC7::LeaseExpirada);
        }

        Relogios::Saudaveis
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Relogios {
    Saudaveis,
    Protecao(ProtecaoC7),
    EvidenciaInvalida(MotivoC7),
}

fn stop_correlation(evento: &EventoOracleC7) -> Option<u64> {
    match evento {
        EventoOracleC7::StopSolicitado { correlacao }
        | EventoOracleC7::StopEmissao { correlacao }
        | EventoOracleC7::StopAceite { correlacao } => Some(*correlacao),
        _ => None,
    }
}

fn trace_event(evento: &EventoOracleC7) -> TraceEvent {
    match evento {
        EventoOracleC7::Captura(_) => TraceEvent::Captura,
        EventoOracleC7::Entrega => TraceEvent::Entrega,
        EventoOracleC7::Observacao(estado) => TraceEvent::Observacao(match estado {
            EstadoObservacaoC7::Ausente => EstadoObservacao::Ausente,
            EstadoObservacaoC7::Valida => EstadoObservacao::Valida,
            EstadoObservacaoC7::Ambigua => EstadoObservacao::Ambigua,
            EstadoObservacaoC7::Invalida { motivo } => EstadoObservacao::Invalida {
                motivo: motivo.clone(),
            },
        }),
        EventoOracleC7::ConfirmAceito { .. } => {
            TraceEvent::Autorizacao(ResultadoAutorizacao::Bloqueada {
                motivo: "sessao_operacional_sem_enable".to_owned(),
            })
        }
        EventoOracleC7::EnableAceito { .. } => {
            TraceEvent::Autorizacao(ResultadoAutorizacao::Autorizada)
        }
        EventoOracleC7::MoveAceito { .. } => TraceEvent::MoveAceito,
        EventoOracleC7::HeartbeatAceito { .. } => TraceEvent::HeartbeatAceito,
        EventoOracleC7::StopSolicitado { .. } => TraceEvent::StopRequest,
        EventoOracleC7::StopEmissao { .. } => TraceEvent::StopEmissao,
        EventoOracleC7::StopAceite { .. } => TraceEvent::StopAceite,
        EventoOracleC7::ZeroLogico { .. } => TraceEvent::ZeroLogico,
        EventoOracleC7::ZeroRodas { .. } => TraceEvent::ZeroRodas,
        EventoOracleC7::CorteLocal => TraceEvent::CorteLocal,
    }
}
