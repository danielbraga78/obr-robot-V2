// Registro tipado append-only para oráculos de fixtures 2C.
// Usa somente timestamps e metadados fornecidos pelo chamador; não valida runtime.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceError {
    IndiceExaurido,
    Reserva { estrutura: &'static str },
    Regressao { atual: u64, solicitado: u64 },
    DuplicadoId { id: u64 },
    DuplicadoOrdinal { ordinal: u64 },
    OrdinalNaoCrescente { atual: u64, solicitado: u64 },
    DominioIncomparavel { atual: String, solicitado: String },
    ReferenciaFutura { id: u64 },
    ReferenciaInexistente { id: u64, referencia: u64 },
}

/// Estado discriminado da observação, conforme 1B; isto não é resultado de runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoObservacao {
    Valida,
    Ausente,
    Ambigua,
    Invalida { motivo: String },
}

/// Estado de autorização registrado para o oráculo; não concede atuação real.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoAutorizacao {
    Autorizada,
    Bloqueada { motivo: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceEvent {
    Captura,
    Entrega,
    Observacao(EstadoObservacao),
    Autorizacao(ResultadoAutorizacao),
    StopRequest,
    StopEmissao,
    StopAceite,
    MoveAceito,
    HeartbeatAceito,
    HeartbeatEnvio,
    ZeroLogico,
    ZeroRodas,
    CorteLocal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEntry {
    timestamp_us: u64,
    dominio: String,
    ordinal: u64,
    id: u64,
    referencias: Vec<u64>,
    evento: TraceEvent,
}

impl TraceEntry {
    pub fn timestamp_us(&self) -> u64 {
        self.timestamp_us
    }

    pub fn dominio(&self) -> &str {
        &self.dominio
    }

    pub fn ordinal(&self) -> u64 {
        self.ordinal
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn referencias(&self) -> &[u64] {
        &self.referencias
    }

    pub fn evento(&self) -> &TraceEvent {
        &self.evento
    }
}

/// Registro de relógio único: timestamps de domínios diferentes não são comparados.
/// A conversão para um domínio comum deve ocorrer explicitamente antes da inserção.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceRegistro {
    eventos: Vec<TraceEntry>,
    indice_ids: HashMap<u64, usize>,
    indice_ordinais: HashMap<u64, usize>,
    dominio: Option<String>,
    ultimo_timestamp: Option<u64>,
    ultimo_ordinal: Option<u64>,
}

impl Default for TraceRegistro {
    fn default() -> Self {
        Self::novo()
    }
}

impl TraceRegistro {
    pub fn novo() -> Self {
        Self {
            eventos: Vec::new(),
            indice_ids: HashMap::new(),
            indice_ordinais: HashMap::new(),
            dominio: None,
            ultimo_timestamp: None,
            ultimo_ordinal: None,
        }
    }

    /// Insere timestamp e domínio explícitos. Ordinais são exclusivos e crescentes;
    /// timestamps iguais são permitidos dentro do domínio único do registro.
    pub fn inserir(
        &mut self,
        evento: TraceEvent,
        id: u64,
        timestamp_us: u64,
        dominio: &str,
        ordinal: u64,
        referencias: Vec<u64>,
    ) -> Result<(), TraceError> {
        let indice = indice_proximo(self.eventos.len())?;

        if self.indice_ids.contains_key(&id) {
            return Err(TraceError::DuplicadoId { id });
        }
        if self.indice_ordinais.contains_key(&ordinal) {
            return Err(TraceError::DuplicadoOrdinal { ordinal });
        }
        if let Some(atual) = self.dominio.as_deref()
            && atual != dominio
        {
            return Err(TraceError::DominioIncomparavel {
                atual: atual.to_owned(),
                solicitado: dominio.to_owned(),
            });
        }
        if let Some(atual) = self.ultimo_timestamp
            && timestamp_us < atual
        {
            return Err(TraceError::Regressao {
                atual,
                solicitado: timestamp_us,
            });
        }
        if let Some(atual) = self.ultimo_ordinal
            && ordinal < atual
        {
            return Err(TraceError::OrdinalNaoCrescente {
                atual,
                solicitado: ordinal,
            });
        }

        for referencia in referencias.iter().copied() {
            if referencia == id {
                return Err(TraceError::ReferenciaFutura { id: referencia });
            }
            if !self.indice_ids.contains_key(&referencia) {
                return Err(TraceError::ReferenciaInexistente { id, referencia });
            }
        }

        self.eventos
            .try_reserve(1)
            .map_err(|_| TraceError::Reserva {
                estrutura: "eventos",
            })?;
        self.indice_ids
            .try_reserve(1)
            .map_err(|_| TraceError::Reserva {
                estrutura: "indice_ids",
            })?;
        self.indice_ordinais
            .try_reserve(1)
            .map_err(|_| TraceError::Reserva {
                estrutura: "indice_ordinais",
            })?;

        self.eventos.push(TraceEntry {
            timestamp_us,
            dominio: dominio.to_owned(),
            ordinal,
            id,
            referencias,
            evento,
        });
        self.indice_ids.insert(id, indice);
        self.indice_ordinais.insert(ordinal, indice);
        self.dominio.get_or_insert_with(|| dominio.to_owned());
        self.ultimo_timestamp = Some(timestamp_us);
        self.ultimo_ordinal = Some(ordinal);
        Ok(())
    }

    pub fn eventos(&self) -> &[TraceEntry] {
        &self.eventos
    }

    pub fn dominio(&self) -> Option<&str> {
        self.dominio.as_deref()
    }

    pub fn ultimo_timestamp(&self) -> Option<u64> {
        self.ultimo_timestamp
    }

    pub fn ultimo_ordinal(&self) -> Option<u64> {
        self.ultimo_ordinal
    }

    pub fn len(&self) -> usize {
        self.eventos.len()
    }

    pub fn is_empty(&self) -> bool {
        self.eventos.is_empty()
    }
}

fn indice_proximo(len: usize) -> Result<usize, TraceError> {
    len.checked_add(1)
        .map(|_| len)
        .ok_or(TraceError::IndiceExaurido)
}

#[cfg(test)]
mod tests {
    use super::{TraceError, indice_proximo};

    #[test]
    fn indice_nao_transborda() {
        assert_eq!(indice_proximo(0), Ok(0));
        assert_eq!(indice_proximo(usize::MAX), Err(TraceError::IndiceExaurido));
    }
}
