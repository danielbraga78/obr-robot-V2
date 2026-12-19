//! Oráculo de referência C8, restrito a fixtures e sem vínculo com runtime/hardware.
//! Perfil conservador: uma sessão/ENABLE e uma época declarada ativa pelo autor;
//! somente quadros GRAY8 e observações Valida aceitas, em sequência crescente.
//! Cada SID começa em G=1: EnableAceito.geracao é o G RECEBIDO pelo ENABLE,
//! não o G resultante. Neste perfil sem revogação/rearme anterior, recebe 1 e
//! incrementa para 2; MoveAceito.geracao deve ser esse 2 resultante (1A §2.1).
//! Wrap é proibido por 1A; múltiplos ENABLE/revogações e esgotamento completo
//! não são modelados. Aceitação/execução não prova recepção do ACK de ENABLE.
//! Não modela parser, ativação de fonte, perfil/ROI/confiança, descarte de envelopes,
//! handshake completo, filas USB, dinâmica física nem transformação cinemática.
//! MOVE novo referencia [ENABLE, observação ativa]; Q crescente comprova novidade
//! apenas neste modelo. As rodas são amostras declaradas, não calculadas.
//! StopAceite é execução, NÃO ACK. ZeroLogico deve coincidir com essa execução;
//! ACK opcional deve referenciar esse zero e ocorrer depois dele por ordinal.
//! ProtecaoConcorrente por si só NÃO afirma que a proteção causou as rodas zero.
//! Para declarar zero por corte: ZeroLogico referencia CorteLocal, no mesmo
//! instante, e ZeroRodas referencia ZeroLogico; isso não exige STOP nem ACK.
//! Essa causalidade é declarada pela fixture, não verificada independentemente.
//! SucessoNominal certifica somente o prefixo até ZeroRodas no perfil acima:
//! MOVE aceito com Q novo e observação fresca, lease e sessão modelados. Não
//! comprova cadência de publicação, recálculo do comando, retomada/sufixo,
//! entrega serial real, causalidade independente ou parada física.

#[allow(dead_code)]
#[path = "trace_2c.rs"]
pub mod trace;

use trace::{EstadoObservacao, TraceError, TraceEvent, TraceRegistro};

pub const DOMINIO_C8: &str = "clock-logico";
pub const PRAZO_LEASE_US: u64 = 150_000;
pub const PRAZO_SESSAO_US: u64 = 400_000;
pub const LIMITE_EMISSAO_C8_US: u64 = 250_000;
pub const LIMITE_ZERO_C8_US: u64 = 300_000;
pub const FRESCOR_US: u64 = 200_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OracleError {
    DominioC8Invalido,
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
pub enum EstadoObservacaoC8 {
    Ausente,
    Valida,
    Ambigua,
    Invalida { motivo: String },
}

/// Eventos do oráculo C8 — espelhados no trace_2c existente para conservar domínio,
/// timestamps, ordinais e referências causais verificáveis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoOracleC8 {
    Captura(QuadroEstrutural),
    Entrega,
    Observacao(EstadoObservacaoC8),
    ConfirmAceito {
        sid: u64,
        q: u32,
    },
    EnableAceito {
        sid: u64,
        q: u32,
        /// G recebido, anterior ao incremento da autorização aceita.
        geracao: u32,
    },
    MoveAceito {
        sid: u64,
        q: u32,
        /// G corrente resultante do ENABLE, não o G que ele recebeu.
        geracao: u32,
        vx: i32,
        wz: i32,
        roda_esquerda: i32,
        roda_direita: i32,
    },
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
    StopAceite {
        correlacao: u64,
    },
    StopAck {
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
pub enum ProtecaoC8 {
    CorteLocal,
    LeaseExpirada,
    SessaoExpirada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoC8 {
    CausalidadeAusenteOuIncorreta,
    QuadroEstruturalInvalido,
    ObservacaoNaoValida,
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
    /// Sucesso do prefixo simulado até ZeroRodas, não da execução posterior.
    /// Referências causais e saídas são evidências declaradas pelo chamador.
    SucessoNominal,
    ProtecaoConcorrente(ProtecaoC8),
    Rejeitado(MotivoC8),
    Indeterminado,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EventoRegistrado {
    evento: EventoOracleC8,
    id: u64,
    timestamp_us: u64,
    ordinal: u64,
    referencias: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistroOracleC8 {
    trace: TraceRegistro,
    eventos: Vec<EventoRegistrado>,
    ultimo_ordinal: Option<u64>,
}

impl Default for RegistroOracleC8 {
    fn default() -> Self {
        Self::novo()
    }
}

impl RegistroOracleC8 {
    pub fn novo() -> Self {
        Self {
            trace: TraceRegistro::novo(),
            eventos: Vec::new(),
            ultimo_ordinal: None,
        }
    }

    pub fn inserir(
        &mut self,
        evento: EventoOracleC8,
        id: u64,
        timestamp_us: u64,
        dominio: &str,
        ordinal: u64,
        referencias: &[u64],
    ) -> Result<(), OracleError> {
        if dominio != DOMINIO_C8 {
            return Err(OracleError::DominioC8Invalido);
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
                referencias.to_vec(),
            )
            .map_err(OracleError::Trace)?;
        self.eventos.push(EventoRegistrado {
            evento,
            id,
            timestamp_us,
            ordinal,
            referencias: referencias.to_vec(),
        });
        self.ultimo_ordinal = Some(ordinal);
        Ok(())
    }

    pub fn trace(&self) -> &TraceRegistro {
        &self.trace
    }

    pub fn t0_us(&self) -> Option<u64> {
        self.visuais()
            .ok()?
            .last()
            .map(|(captura, _)| captura.timestamp_us)
    }

    pub fn t_stop_us(&self) -> Option<u64> {
        self.primeiro(&EventoOracleC8::StopEmissao { correlacao: 0 })
            .map(|e| e.timestamp_us)
    }

    pub fn t_zero_us(&self) -> Option<u64> {
        self.primeiro(&EventoOracleC8::ZeroRodas {
            esquerda: 0,
            direita: 0,
        })
        .map(|e| e.timestamp_us)
    }

    pub fn validar_c8(&self) -> OracleResultado {
        self.classificar().unwrap_or_else(|resultado| resultado)
    }

    fn classificar(&self) -> Result<OracleResultado, OracleResultado> {
        use EventoOracleC8 as E;
        use MotivoC8 as M;
        use OracleResultado as R;
        if self.eventos.is_empty() {
            return Ok(R::Indeterminado);
        }
        if !self.eventos.iter().all(|e| self.trace_metadata_matches(e)) {
            return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
        }
        // Recusa ambiguidades em vez de escolher uma cadeia favorável.
        for modelo in [
            E::ConfirmAceito { sid: 0, q: 0 },
            E::EnableAceito {
                sid: 0,
                q: 0,
                geracao: 0,
            },
            E::StopSolicitado { correlacao: 0 },
            E::StopEmissao { correlacao: 0 },
            E::StopAceite { correlacao: 0 },
            E::StopAck { correlacao: 0 },
            E::ZeroLogico { vx: 0, wz: 0 },
            E::ZeroRodas {
                esquerda: 0,
                direita: 0,
            },
            E::CorteLocal,
        ] {
            if self
                .eventos
                .iter()
                .filter(|e| mesma_variante(&e.evento, &modelo))
                .count()
                > 1
            {
                return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
            }
        }
        let visuais = self.visuais()?;
        let &(captura, observacao) = visuais.last().ok_or(R::Indeterminado)?;
        if !self
            .eventos
            .iter()
            .any(|e| e.ordinal < captura.ordinal && matches!(e.evento, E::MoveAceito { .. }))
        {
            return Err(R::Rejeitado(M::MovimentoInicialNaoDemonstrado));
        }
        let t0 = captura.timestamp_us;
        let expira = t0
            .checked_add(FRESCOR_US)
            .ok_or(R::Rejeitado(M::AritmeticaTemporalInrepresentavel))?;
        let limite_stop = t0
            .checked_add(LIMITE_EMISSAO_C8_US)
            .ok_or(R::Rejeitado(M::AritmeticaTemporalInrepresentavel))?;
        let limite_zero = t0
            .checked_add(LIMITE_ZERO_C8_US)
            .ok_or(R::Rejeitado(M::AritmeticaTemporalInrepresentavel))?;
        let confirm = self
            .primeiro(&E::ConfirmAceito { sid: 0, q: 0 })
            .ok_or(R::Indeterminado)?;
        let enable = self
            .primeiro(&E::EnableAceito {
                sid: 0,
                q: 0,
                geracao: 0,
            })
            .ok_or(R::Indeterminado)?;
        let pedido = self.primeiro(&E::StopSolicitado { correlacao: 0 });
        let emissao = self.primeiro(&E::StopEmissao { correlacao: 0 });
        let aceite = self.primeiro(&E::StopAceite { correlacao: 0 });
        let ack = self.primeiro(&E::StopAck { correlacao: 0 });
        let logico = self.primeiro(&E::ZeroLogico { vx: 0, wz: 0 });
        let rodas = self.primeiro(&E::ZeroRodas {
            esquerda: 0,
            direita: 0,
        });
        let corte = self.primeiro(&E::CorteLocal);
        // Escolhe causa por referência explícita, nunca por proximidade temporal.
        let zero_por_corte = logico
            .zip(corte)
            .is_some_and(|(l, c)| self.referencias_exatas(l, &[c.id]));
        let causa_logico = if zero_por_corte { corte } else { aceite };
        if zero_por_corte && ack.is_some() {
            // Um corte não demonstra execução/ACK do comando STOP.
            return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
        }

        // Toda aresta fornecida deve ser verdadeira mesmo em proteção concorrente.
        for (filho, pai) in [
            (pedido, Some(observacao)),
            (emissao, pedido),
            (aceite, emissao),
            (logico, causa_logico),
            (rodas, logico),
            (ack, logico),
        ] {
            if let Some(filho) = filho {
                let pai = pai.ok_or(R::Indeterminado)?;
                if !self.referencias_exatas(filho, &[pai.id]) {
                    return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
                }
            }
        }
        for e in [pedido, emissao, aceite, ack].into_iter().flatten() {
            if stop_correlation(&e.evento) == Some(0)
                || pedido
                    .is_some_and(|p| stop_correlation(&p.evento) != stop_correlation(&e.evento))
            {
                return Err(R::Rejeitado(M::CorrelacaoStopDivergente));
            }
        }
        if let Some(p) = pedido
            && p.timestamp_us < expira
        {
            // A amostra já deve estar expirada na solicitação. A ordem causal
            // pedido -> emissão limita o pedido pelo teto de emissão, não por
            // uma igualdade artificial ao primeiro instante expirado.
            return Err(R::Rejeitado(M::OrdemTemporalInvalida));
        }
        if let Some(e) = emissao {
            if e.timestamp_us < expira {
                return Err(R::Rejeitado(M::OrdemTemporalInvalida));
            }
            if e.timestamp_us > limite_stop {
                return Err(R::Rejeitado(M::PrazoEmissaoExcedido));
            }
        }
        if let Some(l) = logico {
            if !matches!(l.evento, E::ZeroLogico { vx: 0, wz: 0 }) {
                return Err(R::Rejeitado(M::ZeroLogicoNaoDemonstrado));
            }
            if causa_logico.is_none_or(|causa| causa.timestamp_us != l.timestamp_us) {
                return Err(R::Rejeitado(M::OrdemTemporalInvalida));
            }
        }
        if let Some(r) = rodas {
            if !matches!(
                r.evento,
                E::ZeroRodas {
                    esquerda: 0,
                    direita: 0
                }
            ) {
                return Err(R::Rejeitado(M::ZeroRodasNaoDemonstrado));
            }
            // O teto nominal C8 não mede uma parada causada pelo corte local.
            if !zero_por_corte && r.timestamp_us > limite_zero {
                return Err(R::Rejeitado(M::PrazoZeroRodasExcedido));
            }
        }
        let ultimo_move = self.eventos.iter().rev().find(|e| {
            matches!(e.evento, E::MoveAceito { .. })
                && corte.is_none_or(|c| e.ordinal < c.ordinal)
                && rodas.is_none_or(|r| e.ordinal < r.ordinal)
        });
        if let Some(c) = corte
            && ultimo_move.is_none_or(|m| !self.referencias_exatas(c, &[m.id]))
        {
            return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
        }
        // Não observa o futuro após o zero. Corte anterior ao zero encerra a
        // avaliação nominal sem impor emissão STOP antes desse corte.
        let terminal = match (rodas, corte) {
            (Some(r), Some(c)) if c.ordinal < r.ordinal => c,
            (Some(r), _) => r,
            (None, Some(c)) => c,
            (None, None) => self.eventos.last().ok_or(R::Indeterminado)?,
        };
        self.saude(confirm, enable, &visuais, pedido, logico, terminal)?;
        if corte.is_some_and(|c| c.ordinal <= terminal.ordinal) {
            return Ok(R::ProtecaoConcorrente(ProtecaoC8::CorteLocal));
        }
        if [pedido, emissao, aceite, logico, rodas]
            .iter()
            .any(|e| e.is_none())
        {
            return Ok(R::Indeterminado);
        }
        Ok(R::SucessoNominal)
    }

    fn primeiro(&self, modelo: &EventoOracleC8) -> Option<&EventoRegistrado> {
        self.eventos
            .iter()
            .find(|e| mesma_variante(&e.evento, modelo))
    }

    /// Só aceita cadeias visuais completas. Não implementa o algoritmo geral de
    /// descarte/envelope de 1B: entradas fora deste perfil não podem dar nominal.
    fn visuais(&self) -> Result<Vec<(&EventoRegistrado, &EventoRegistrado)>, OracleResultado> {
        use EventoOracleC8 as E;
        use MotivoC8 as M;
        use OracleResultado as R;
        let mut resultado: Vec<(&EventoRegistrado, &EventoRegistrado)> = Vec::new();
        let visuais: Vec<_> = self
            .eventos
            .iter()
            .filter(|e| matches!(e.evento, E::Captura(_) | E::Entrega | E::Observacao(_)))
            .collect();
        if visuais.len() % 3 != 0 {
            return Err(R::Indeterminado);
        }
        for tripla in visuais.as_chunks::<3>().0 {
            let (c, d, o) = (tripla[0], tripla[1], tripla[2]);
            let E::Captura(q) = &c.evento else {
                return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
            };
            if !q.evidencia_valida(c.timestamp_us) {
                return Err(R::Rejeitado(M::QuadroEstruturalInvalido));
            }
            if !matches!(d.evento, E::Entrega)
                || !self.referencias_exatas(c, &[])
                || !self.referencias_exatas(d, &[c.id])
                || !self.referencias_exatas(o, &[d.id])
            {
                return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
            }
            if !matches!(o.evento, E::Observacao(EstadoObservacaoC8::Valida)) {
                return Err(R::Rejeitado(M::ObservacaoNaoValida));
            }
            if d.timestamp_us != o.timestamp_us
                || o.timestamp_us
                    .checked_sub(c.timestamp_us)
                    .is_none_or(|idade| idade >= FRESCOR_US)
            {
                return Err(R::Rejeitado(M::OrdemTemporalInvalida));
            }
            if let Some((anterior, _)) = resultado.last() {
                let E::Captura(qa) = &anterior.evento else {
                    unreachable!()
                };
                if q.epoca_fonte != qa.epoca_fonte
                    || c.timestamp_us <= anterior.timestamp_us
                    || o.timestamp_us - anterior.timestamp_us >= FRESCOR_US
                {
                    return Err(R::Rejeitado(M::OrdemTemporalInvalida));
                }
            }
            resultado.push((c, o));
        }
        Ok(resultado)
    }

    fn trace_metadata_matches(&self, evento: &EventoRegistrado) -> bool {
        self.trace
            .eventos()
            .iter()
            .find(|e| e.id() == evento.id)
            .is_some_and(|e| {
                e.timestamp_us() == evento.timestamp_us
                    && e.ordinal() == evento.ordinal
                    && e.dominio() == DOMINIO_C8
                    && e.referencias() == evento.referencias
                    && e.evento() == &trace_event(&evento.evento)
            })
    }

    fn referencias_exatas(&self, evento: &EventoRegistrado, esperadas: &[u64]) -> bool {
        evento.referencias == esperadas && self.trace_metadata_matches(evento)
    }

    fn saude(
        &self,
        confirm: &EventoRegistrado,
        enable: &EventoRegistrado,
        visuais: &[(&EventoRegistrado, &EventoRegistrado)],
        pedido: Option<&EventoRegistrado>,
        logico: Option<&EventoRegistrado>,
        terminal: &EventoRegistrado,
    ) -> Result<(), OracleResultado> {
        use EventoOracleC8 as E;
        use MotivoC8 as M;
        use OracleResultado as R;
        let E::ConfirmAceito { sid, q: 1 } = confirm.evento else {
            return Err(R::Rejeitado(M::SequenciaSessaoInvalida));
        };
        if sid == 0 || !self.referencias_exatas(confirm, &[]) {
            return Err(R::Rejeitado(M::SequenciaSessaoInvalida));
        }
        let E::EnableAceito { geracao, .. } = enable.evento else {
            unreachable!()
        };
        if !self.referencias_exatas(enable, &[confirm.id]) {
            return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
        }
        let geracao_resultante = geracao
            .checked_add(1)
            .ok_or(R::Rejeitado(M::SequenciaSessaoInvalida))?;
        if geracao != 1 {
            // Uma única autorização, sem transições omitidas: SID começou G=1.
            return Err(R::Rejeitado(M::SequenciaSessaoInvalida));
        }
        let mut sessao = confirm.timestamp_us;
        let mut lease: Option<u64> = None;
        let mut q_atual = 1;
        let mut move_visto = false;
        let mut habilitado = false;
        for e in self
            .eventos
            .iter()
            .filter(|e| e.ordinal <= terminal.ordinal)
        {
            if e.ordinal < confirm.ordinal {
                if matches!(
                    e.evento,
                    E::EnableAceito { .. } | E::MoveAceito { .. } | E::HeartbeatAceito { .. }
                ) {
                    return Err(R::Rejeitado(M::SequenciaSessaoInvalida));
                }
                continue;
            }
            // Prazos primeiro, inclusive no empate com um comando de renovação.
            // Compara o PRIMEIRO vencimento; sessão vence apenas no empate.
            // Uma soma de duração positiva que excede u64 não demonstra
            // vencimento em nenhum instante deste domínio. Primeiro preserva
            // o outro vencimento representável já observado; só depois reporta
            // aritmética insuficiente para declarar saúde. Sem wrap/saturação.
            let ds = sessao.checked_add(PRAZO_SESSAO_US);
            let dl = lease.and_then(|t| t.checked_add(PRAZO_LEASE_US));
            if ds.is_some_and(|s| s <= e.timestamp_us && dl.is_none_or(|d| s <= d)) {
                return Err(R::ProtecaoConcorrente(ProtecaoC8::SessaoExpirada));
            }
            if dl.is_some_and(|d| d <= e.timestamp_us) {
                return Err(R::ProtecaoConcorrente(ProtecaoC8::LeaseExpirada));
            }
            if ds.is_none() || (lease.is_some() && dl.is_none()) {
                return Err(R::Rejeitado(M::AritmeticaTemporalInrepresentavel));
            }
            if logico.is_some_and(|l| e.id == l.id) {
                // Execução STOP/zero lógico cancela lease, não renova sessão.
                lease = None;
            }
            let (s, q) = match e.evento {
                E::EnableAceito { sid, q, .. }
                | E::MoveAceito { sid, q, .. }
                | E::HeartbeatAceito { sid, q } => (sid, q),
                _ => continue,
            };
            if s != sid {
                return Err(R::Rejeitado(M::SessaoDivergente));
            }
            if q <= q_atual {
                return Err(R::Rejeitado(M::SequenciaSessaoInvalida));
            }
            q_atual = q;
            match e.evento {
                E::EnableAceito { .. } => habilitado = true,
                E::HeartbeatAceito { .. } => {
                    if !self.referencias_exatas(e, &[confirm.id]) {
                        return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
                    }
                    sessao = e.timestamp_us;
                }
                E::MoveAceito {
                    geracao: g,
                    vx,
                    wz,
                    roda_esquerda,
                    roda_direita,
                    ..
                } => {
                    let &(c, o) = visuais
                        .iter()
                        .rev()
                        .find(|(_, o)| o.ordinal < e.ordinal)
                        .ok_or(R::Rejeitado(M::MovimentoInicialNaoDemonstrado))?;
                    if !self.referencias_exatas(e, &[enable.id, o.id]) {
                        return Err(R::Rejeitado(M::CausalidadeAusenteOuIncorreta));
                    }
                    if !habilitado || g != geracao_resultante {
                        return Err(R::Rejeitado(M::SequenciaSessaoInvalida));
                    }
                    if e.timestamp_us - c.timestamp_us >= FRESCOR_US
                        || pedido.is_some_and(|p| p.ordinal < e.ordinal)
                        || (vx == 0 && wz == 0)
                        || (roda_esquerda == 0 && roda_direita == 0)
                    {
                        return Err(R::Rejeitado(M::MovimentoInicialNaoDemonstrado));
                    }
                    move_visto = true;
                    lease = Some(e.timestamp_us);
                }
                _ => unreachable!(),
            }
        }
        if !move_visto {
            return Err(R::Rejeitado(M::MovimentoInicialNaoDemonstrado));
        }
        Ok(())
    }
}

fn mesma_variante(a: &EventoOracleC8, b: &EventoOracleC8) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}

fn stop_correlation(evento: &EventoOracleC8) -> Option<u64> {
    match evento {
        EventoOracleC8::StopSolicitado { correlacao }
        | EventoOracleC8::StopEmissao { correlacao }
        | EventoOracleC8::StopAceite { correlacao }
        | EventoOracleC8::StopAck { correlacao } => Some(*correlacao),
        _ => None,
    }
}

fn trace_event(evento: &EventoOracleC8) -> TraceEvent {
    match evento {
        EventoOracleC8::Captura(_) => TraceEvent::Captura,
        EventoOracleC8::Entrega => TraceEvent::Entrega,
        EventoOracleC8::Observacao(estado) => TraceEvent::Observacao(match estado {
            EstadoObservacaoC8::Ausente => EstadoObservacao::Ausente,
            EstadoObservacaoC8::Valida => EstadoObservacao::Valida,
            EstadoObservacaoC8::Ambigua => EstadoObservacao::Ambigua,
            EstadoObservacaoC8::Invalida { motivo } => EstadoObservacao::Invalida {
                motivo: motivo.clone(),
            },
        }),
        EventoOracleC8::ConfirmAceito { .. } => {
            trace::TraceEvent::Autorizacao(trace::ResultadoAutorizacao::Bloqueada {
                motivo: "sessao_operacional_sem_enable".to_owned(),
            })
        }
        EventoOracleC8::EnableAceito { .. } => {
            trace::TraceEvent::Autorizacao(trace::ResultadoAutorizacao::Autorizada)
        }
        EventoOracleC8::MoveAceito { .. } => trace::TraceEvent::MoveAceito,
        EventoOracleC8::HeartbeatAceito { .. } => trace::TraceEvent::HeartbeatAceito,
        EventoOracleC8::StopSolicitado { .. } => trace::TraceEvent::StopRequest,
        EventoOracleC8::StopEmissao { .. } => trace::TraceEvent::StopEmissao,
        EventoOracleC8::StopAceite { .. } => trace::TraceEvent::StopAceite,
        EventoOracleC8::StopAck { .. } => {
            trace::TraceEvent::Autorizacao(trace::ResultadoAutorizacao::Bloqueada {
                motivo: "ack_stop_apos_zero_logico".to_owned(),
            })
        }
        EventoOracleC8::ZeroLogico { .. } => trace::TraceEvent::ZeroLogico,
        EventoOracleC8::ZeroRodas { .. } => trace::TraceEvent::ZeroRodas,
        EventoOracleC8::CorteLocal => trace::TraceEvent::CorteLocal,
    }
}

#[cfg(test)]
mod testes_aritmetica_saude {
    use super::*;

    // Isola saude(): classificar() recusaria antes um orçamento C8 que
    // ultrapassasse u64::MAX e não exercitaria os checked_add independentes.
    // Isto NÃO é uma fixture C8 nominal completa.
    fn registro(confirm: u64, movimento: u64) -> RegistroOracleC8 {
        registro_com_heartbeat(confirm, movimento, true)
    }

    fn registro_com_heartbeat(confirm: u64, movimento: u64, heartbeat: bool) -> RegistroOracleC8 {
        let mut r = RegistroOracleC8::novo();
        let quadro = QuadroEstrutural {
            epoca_fonte: "epoca".into(),
            timestamp_captura_us: movimento - 1,
            formato: FormatoQuadro::Gray8,
            largura: 1,
            altura: 1,
            stride: 1,
            canais: 1,
            comprimento_dados: 1,
        };
        for (i, (evento, tempo, referencias)) in [
            (
                EventoOracleC8::ConfirmAceito { sid: 7, q: 1 },
                confirm,
                vec![],
            ),
            (
                EventoOracleC8::EnableAceito {
                    sid: 7,
                    q: 2,
                    geracao: 1,
                },
                confirm + 1,
                vec![1],
            ),
            (EventoOracleC8::Captura(quadro), movimento - 1, vec![]),
            (EventoOracleC8::Entrega, movimento - 1, vec![3]),
            (
                EventoOracleC8::Observacao(EstadoObservacaoC8::Valida),
                movimento - 1,
                vec![4],
            ),
            (
                EventoOracleC8::MoveAceito {
                    sid: 7,
                    q: 3,
                    geracao: 2,
                    vx: 1,
                    wz: 0,
                    roda_esquerda: 1,
                    roda_direita: 1,
                },
                movimento,
                vec![2, 5],
            ),
            (
                EventoOracleC8::HeartbeatAceito { sid: 7, q: 4 },
                movimento,
                vec![1],
            ),
        ]
        .into_iter()
        .enumerate()
        {
            if i == 6 && !heartbeat {
                continue;
            }
            let id = i as u64 + 1;
            r.inserir(evento, id, tempo, DOMINIO_C8, id, &referencias)
                .unwrap();
        }
        r
    }

    fn saude(r: &RegistroOracleC8) -> Result<(), OracleResultado> {
        r.saude(
            &r.eventos[0],
            &r.eventos[1],
            &r.visuais().unwrap(),
            None,
            None,
            r.eventos.last().unwrap(),
        )
    }

    #[test]
    fn checked_add_sessao_aceita_max_e_rejeita_max_mais_um() {
        assert_eq!(
            saude(&registro(u64::MAX - PRAZO_SESSAO_US, u64::MAX - 200_000)),
            Ok(())
        );
        assert_eq!(
            saude(&registro(
                u64::MAX - PRAZO_SESSAO_US + 1,
                u64::MAX - 200_000
            )),
            Err(OracleResultado::Rejeitado(
                MotivoC8::AritmeticaTemporalInrepresentavel
            ))
        );
    }

    #[test]
    fn checked_add_lease_aceita_max_e_rejeita_max_mais_um() {
        assert_eq!(
            saude(&registro(
                u64::MAX - PRAZO_SESSAO_US,
                u64::MAX - PRAZO_LEASE_US
            )),
            Ok(())
        );
        assert_eq!(
            saude(&registro(
                u64::MAX - PRAZO_SESSAO_US,
                u64::MAX - PRAZO_LEASE_US + 1
            )),
            Err(OracleResultado::Rejeitado(
                MotivoC8::AritmeticaTemporalInrepresentavel
            ))
        );
    }

    fn terminar_em(r: &mut RegistroOracleC8, tempo: u64) {
        r.inserir(EventoOracleC8::CorteLocal, 8, tempo, DOMINIO_C8, 8, &[6])
            .unwrap();
    }

    #[test]
    fn overflow_sessao_nao_oculta_lease_representavel_vencido() {
        for (tempo, esperado) in [
            (
                u64::MAX - 50_001,
                OracleResultado::Rejeitado(MotivoC8::AritmeticaTemporalInrepresentavel),
            ),
            (
                u64::MAX - 50_000,
                OracleResultado::ProtecaoConcorrente(ProtecaoC8::LeaseExpirada),
            ),
            (
                u64::MAX,
                OracleResultado::ProtecaoConcorrente(ProtecaoC8::LeaseExpirada),
            ),
        ] {
            // HEARTBEAT renova sessão além do domínio u64; lease vence em MAX-50000.
            let mut r = registro(u64::MAX - 500_000, u64::MAX - 200_000);
            terminar_em(&mut r, tempo);
            assert_eq!(saude(&r), Err(esperado), "tempo={tempo}");
        }
    }

    #[test]
    fn overflow_lease_nao_oculta_sessao_representavel_vencida() {
        for (tempo, esperado) in [
            (
                u64::MAX - 1,
                OracleResultado::Rejeitado(MotivoC8::AritmeticaTemporalInrepresentavel),
            ),
            (
                u64::MAX,
                OracleResultado::ProtecaoConcorrente(ProtecaoC8::SessaoExpirada),
            ),
        ] {
            // Sem heartbeat: sessão vence em MAX; lease seria MAX+50000.
            let mut r = registro_com_heartbeat(u64::MAX - 400_000, u64::MAX - 100_000, false);
            terminar_em(&mut r, tempo);
            assert_eq!(saude(&r), Err(esperado), "tempo={tempo}");
        }
    }

    #[test]
    fn prazos_representaveis_no_fim_do_dominio_preservam_primeiro_vencimento_e_empate() {
        for (confirm, movimento, esperado) in [
            (
                u64::MAX - 400_000,
                u64::MAX - 150_000,
                ProtecaoC8::SessaoExpirada,
            ),
            (
                u64::MAX - 400_000,
                u64::MAX - 150_001,
                ProtecaoC8::LeaseExpirada,
            ),
            (
                u64::MAX - 400_001,
                u64::MAX - 150_000,
                ProtecaoC8::SessaoExpirada,
            ),
        ] {
            let mut r = registro_com_heartbeat(confirm, movimento, false);
            terminar_em(&mut r, u64::MAX);
            assert_eq!(
                saude(&r),
                Err(OracleResultado::ProtecaoConcorrente(esperado))
            );
        }
    }
}
