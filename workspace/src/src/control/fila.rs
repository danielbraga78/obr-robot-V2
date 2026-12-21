use std::collections::VecDeque;

use crate::vision::observacao::Payload;
use crate::vision::quadro::Envelope;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntradaObservacao {
    pub envelope: Option<Envelope>,
    pub dominio_comparavel: bool,
    pub payload: Payload,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entrega {
    pub ordinal: u64,
    pub entrada: EntradaObservacao,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErroFila {
    OrdinalEsgotado,
    Capacidade,
}

#[derive(Debug)]
pub struct FilaObservacoes {
    fila: VecDeque<Entrega>,
    capacidade: usize,
    proximo_ordinal: u64,
}

impl FilaObservacoes {
    pub fn nova(capacidade: usize) -> Self {
        Self {
            fila: VecDeque::new(),
            capacidade,
            proximo_ordinal: 0,
        }
    }

    pub fn publicar(&mut self, entrada: EntradaObservacao) -> Result<u64, ErroFila> {
        if self.fila.len() >= self.capacidade {
            return Err(ErroFila::Capacidade);
        }

        let ordinal = self.proximo_ordinal;
        let proximo = ordinal.checked_add(1).ok_or(ErroFila::OrdinalEsgotado)?;
        self.fila.push_back(Entrega { ordinal, entrada });
        self.proximo_ordinal = proximo;
        Ok(ordinal)
    }

    /// Retira apenas o que estava publicado no momento da chamada.
    pub fn retirar_lote(&mut self) -> Vec<Entrega> {
        std::mem::take(&mut self.fila).into_iter().collect()
    }

    /// Descarta entradas sem reutilizar ordinais já atribuídos.
    pub fn limpar(&mut self) {
        self.fila.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::{EntradaObservacao, ErroFila, FilaObservacoes};
    use crate::vision::observacao::Payload;
    use crate::vision::quadro::{Envelope, EpocaFonte};

    fn entrada(captura_us: u64) -> EntradaObservacao {
        EntradaObservacao {
            envelope: Some(Envelope {
                epoca_fonte: EpocaFonte(1),
                timestamp_captura_us: captura_us,
            }),
            dominio_comparavel: true,
            payload: Payload::Ausente,
        }
    }

    #[test]
    fn ordinal_esgotado_nao_faz_wrap_nem_descarta_itens_existentes() {
        let mut fila = FilaObservacoes::nova(2);
        assert_eq!(fila.publicar(entrada(1)), Ok(0));
        fila.proximo_ordinal = u64::MAX;

        assert_eq!(fila.publicar(entrada(2)), Err(ErroFila::OrdinalEsgotado));
        let lote = fila.retirar_lote();
        assert_eq!(lote.len(), 1);
        assert_eq!(lote[0].ordinal, 0);
        assert_eq!(lote[0].entrada.envelope.unwrap().timestamp_captura_us, 1);
    }
}
