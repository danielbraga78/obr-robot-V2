#[path = "fixtures/clock_2c.rs"]
mod fixture;

use fixture::{ClockError, MonotonicClock};

#[test]
fn teste_relogio_inicia_em_zero() {
    let clock = MonotonicClock::novo();
    assert_eq!(clock.agora(), 0);
    assert!(!clock.esta_pausado());
}

#[test]
fn teste_relogio_avanca() {
    let mut clock = MonotonicClock::novo();
    clock.avancar(1000).unwrap();
    assert_eq!(clock.agora(), 1000);
}

#[test]
fn teste_relogio_agora_retorna_valor() {
    let clock = MonotonicClock::novo();
    assert_eq!(clock.agora(), 0);
    // Note: clock.agora() não avança, então precisamos avançar separadamente
    let mut clock_mut = MonotonicClock::novo();
    clock_mut.avancar(500).unwrap();
    assert_eq!(clock_mut.agora(), 500);
}

#[test]
fn teste_relogio_pausado_nao_avanca() {
    let mut clock = MonotonicClock::novo();
    clock.avancar(100).unwrap();
    clock.definir_pausa(true);
    clock.avancar(200).unwrap();
    assert_eq!(clock.agora(), 100); // não deve ter avançado
}

#[test]
fn teste_nova_instancia_comeca_em_zero_sem_alterar_a_anterior() {
    let mut clock = MonotonicClock::novo();
    clock.avancar(100).unwrap();
    let nova = MonotonicClock::novo();
    assert_eq!(clock.agora(), 100);
    assert_eq!(nova.agora(), 0);
    assert!(!nova.esta_pausado());
}

#[test]
fn teste_relogio_overflow_preserva_tempo_anterior() {
    let mut clock = MonotonicClock::novo();
    clock.avancar(u64::MAX).unwrap();
    assert_eq!(
        clock.avancar(1),
        Err(ClockError::Overflow {
            valor: u64::MAX,
            delta: 1,
        })
    );
    assert_eq!(clock.agora(), u64::MAX);
}

#[test]
fn teste_relogio_overflow_max_mais_dois_preserva_tempo_anterior() {
    let mut clock = MonotonicClock::novo();
    clock.avancar(u64::MAX).unwrap();
    assert_eq!(
        clock.avancar(2),
        Err(ClockError::Overflow {
            valor: u64::MAX,
            delta: 2,
        })
    );
    assert_eq!(clock.agora(), u64::MAX);
}

#[test]
fn teste_relogio_definir_nao_retrocede() {
    let mut clock = MonotonicClock::novo();
    clock.avancar(100).unwrap();
    assert_eq!(
        clock.definir(0),
        Err(ClockError::Regressao {
            atual: 100,
            solicitado: 0,
        })
    );
    assert_eq!(clock.agora(), 100);
}

#[test]
fn teste_relogio_definir_valor_futuro() {
    let mut clock = MonotonicClock::novo();
    clock.definir(42).unwrap();
    assert_eq!(clock.agora(), 42);
}

#[test]
fn teste_relogio_zero_delta() {
    let mut clock = MonotonicClock::novo();
    clock.avancar(0).unwrap();
    assert_eq!(clock.agora(), 0);
}

#[test]
fn teste_relogio_pausa_e_retoma() {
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
fn teste_relogio_agora_nao_mutante() {
    let clock = MonotonicClock::novo();
    let valor_original = clock.agora();
    let agora = clock.agora();
    assert_eq!(agora, valor_original);
    // clock.agora() deve ser inalterado após chamar agora
    assert_eq!(clock.agora(), 0);
}
