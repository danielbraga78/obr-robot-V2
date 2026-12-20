// Fixture do relógio monotônico controlável para a Parte 2C do Plano.
// Fornece um relógio em memória com avanço determinístico e sem wrap.

/// Erro ao tentar avançar o relógio além do intervalo representável.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockError {
    Overflow { valor: u64, delta: u64 },
    Regressao { atual: u64, solicitado: u64 },
}

/// Estado interno do relógio monotônico.
#[derive(Debug, PartialEq, Eq)]
pub struct MonotonicClock {
    /// Valor atual do relógio em microssegundos (ou outra unidade monotônica).
    valor: u64,
    /// Flag indicando se o relógio está pausado.
    pausado: bool,
}

impl MonotonicClock {
    /// Cria um novo relógio monotônico iniciando em zero.
    pub fn novo() -> Self {
        Self {
            valor: 0,
            pausado: false,
        }
    }

    /// Retorna o valor atual do relógio sem avançar.
    pub fn agora(&self) -> u64 {
        self.valor
    }

    /// Informa se o relógio está pausado.
    pub fn esta_pausado(&self) -> bool {
        self.pausado
    }

    /// Avança o relógio por delta microssegundos.
    /// Retorna o novo valor ou informa overflow sem alterar o tempo anterior.
    pub fn avancar(&mut self, delta: u64) -> Result<u64, ClockError> {
        if self.pausado {
            return Ok(self.valor);
        }
        let novo = self.valor.checked_add(delta).ok_or(ClockError::Overflow {
            valor: self.valor,
            delta,
        })?;
        self.valor = novo;
        Ok(self.valor)
    }

    /// Define um valor futuro ou igual, recusando qualquer regressão temporal.
    pub fn definir(&mut self, valor: u64) -> Result<(), ClockError> {
        if valor < self.valor {
            return Err(ClockError::Regressao {
                atual: self.valor,
                solicitado: valor,
            });
        }
        self.valor = valor;
        Ok(())
    }

    /// Define o relógio como pausado ou ativo.
    pub fn definir_pausa(&mut self, pausado: bool) {
        self.pausado = pausado;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relogio_inicia_em_zero() {
        let clock = MonotonicClock::novo();
        assert_eq!(clock.agora(), 0);
        assert!(!clock.esta_pausado());
    }

    #[test]
    fn relogio_avanca() {
        let mut clock = MonotonicClock::novo();
        clock.avancar(1000).unwrap();
        assert_eq!(clock.agora(), 1000);
    }

    #[test]
    fn relogio_agora_retorna_valor() {
        let clock = MonotonicClock::novo();
        assert_eq!(clock.agora(), 0);
        let mut clock_mut = MonotonicClock::novo();
        clock_mut.avancar(500).unwrap();
        assert_eq!(clock_mut.agora(), 500);
    }

    #[test]
    fn relogio_pausado_nao_avanca() {
        let mut clock = MonotonicClock::novo();
        clock.avancar(100).unwrap();
        clock.definir_pausa(true);
        clock.avancar(200).unwrap();
        assert_eq!(clock.agora(), 100); // não deve ter avançado
    }

    #[test]
    fn nova_instancia_comeca_em_zero_sem_alterar_a_anterior() {
        let mut clock = MonotonicClock::novo();
        clock.avancar(100).unwrap();
        let nova = MonotonicClock::novo();
        assert_eq!(clock.agora(), 100);
        assert_eq!(nova.agora(), 0);
        assert!(!nova.esta_pausado());
    }

    #[test]
    fn relogio_overflow_informa_erro_e_preserva_valor() {
        let mut clock = MonotonicClock::novo();
        clock.avancar(u64::MAX).unwrap();
        let resultado = clock.avancar(1);
        assert_eq!(
            resultado,
            Err(ClockError::Overflow {
                valor: u64::MAX,
                delta: 1,
            })
        );
        assert_eq!(clock.agora(), u64::MAX);
    }

    #[test]
    fn relogio_overflow_max_mais_dois_preserva_valor() {
        let mut clock = MonotonicClock::novo();
        clock.avancar(u64::MAX).unwrap();
        let resultado = clock.avancar(2);
        assert_eq!(
            resultado,
            Err(ClockError::Overflow {
                valor: u64::MAX,
                delta: 2,
            })
        );
        assert_eq!(clock.agora(), u64::MAX);
    }

    #[test]
    fn relogio_zero_delta() {
        let mut clock = MonotonicClock::novo();
        clock.avancar(0).unwrap();
        assert_eq!(clock.agora(), 0);
    }

    #[test]
    fn relogio_pausa_e_retoma() {
        let mut clock = MonotonicClock::novo();
        clock.avancar(100).unwrap();
        assert_eq!(clock.agora(), 100);
        clock.definir_pausa(true);
        clock.avancar(200).unwrap();
        assert_eq!(clock.agora(), 100); // não avança enquanto pausado
        clock.definir_pausa(false);
        clock.avancar(50).unwrap();
        assert_eq!(clock.agora(), 150); // retoma e avança
    }

    #[test]
    fn relogio_agora_nao_mutante() {
        let clock = MonotonicClock::novo();
        let valor_original = clock.agora();
        let agora = clock.agora();
        assert_eq!(agora, valor_original);
        // clock.agora() deve ser inalterado após chamar agora
        assert_eq!(clock.agora(), 0);
    }
}
