#[allow(dead_code)]
#[path = "support/cenarios.rs"]
mod cenarios;

use cenarios::ReplaySimulado;
use obr_robot::vision::observacao::MotivoInvalida;

#[test]
fn replay_base_unica_soma_deslocamento_a_base() {
    let replay = ReplaySimulado::novo(10_020_000, 700_000);

    assert_eq!(replay.normalizar(730_000), Ok(10_050_000));
}

#[test]
fn primeiro_registro_normaliza_para_base() {
    let replay = ReplaySimulado::novo(10_020_000, 700_000);

    assert_eq!(replay.normalizar(700_000), Ok(10_020_000));
}

#[test]
fn repeticao_preserva_carimbo_sem_rebase_por_entrega() {
    let replay = ReplaySimulado::novo(10_020_000, 700_000);

    assert_eq!(replay.normalizar(730_000), Ok(10_050_000));
    assert_eq!(replay.normalizar(760_000), Ok(10_080_000));
    assert_eq!(replay.normalizar(730_000), Ok(10_050_000));
    assert_eq!(replay.normalizar(700_000), Ok(10_020_000));
}

#[test]
fn registro_anterior_ao_primeiro_retorna_erro_aritmetico() {
    let replay = ReplaySimulado::novo(10_020_000, 700_000);

    assert_eq!(replay.normalizar(699_999), Err(MotivoInvalida::Aritmetica));
}

#[test]
fn overflow_da_soma_retorna_erro_aritmetico() {
    let replay = ReplaySimulado::novo(u64::MAX, 700_000);

    assert_eq!(replay.normalizar(700_000), Ok(u64::MAX));
    assert_eq!(replay.normalizar(700_001), Err(MotivoInvalida::Aritmetica));
}
