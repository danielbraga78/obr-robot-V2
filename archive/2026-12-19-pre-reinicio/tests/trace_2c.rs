//! Testes comportamentais do oráculo de rastreamento 2C.
//! Cobrem somente fixtures em memória; não validam implementação/runtime do robô.

#[path = "fixtures/trace_2c.rs"]
mod fixture;

use fixture::{EstadoObservacao, ResultadoAutorizacao, TraceError, TraceEvent, TraceRegistro};

#[test]
fn registro_vazio_nao_confunde_zero_com_timestamp_inicial() {
    let registro = TraceRegistro::novo();
    assert!(registro.is_empty());
    assert_eq!(registro.len(), 0);
    assert_eq!(registro.ultimo_timestamp(), None);
    assert_eq!(registro.ultimo_ordinal(), None);
    assert_eq!(registro.dominio(), None);
}

#[test]
fn insere_timestamp_explicito_em_microssegundos_e_expoe_metadados() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 10, 200_000, "clock-logico", 7, vec![])
        .unwrap();

    let entrada = &registro.eventos()[0];
    assert_eq!(entrada.timestamp_us(), 200_000);
    assert_eq!(entrada.dominio(), "clock-logico");
    assert_eq!(entrada.ordinal(), 7);
    assert_eq!(entrada.id(), 10);
    assert!(entrada.referencias().is_empty());
    assert_eq!(entrada.evento(), &TraceEvent::Captura);
    assert_eq!(registro.ultimo_timestamp(), Some(200_000));
    assert_eq!(registro.ultimo_ordinal(), Some(7));
}

#[test]
fn aceita_timestamp_zero_e_tempos_iguais_ordenados_por_ordinal() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 10, 0, "clock", 40, vec![])
        .unwrap();
    registro
        .inserir(TraceEvent::Entrega, 11, 0, "clock", 41, vec![10])
        .unwrap();

    let entradas = registro.eventos();
    assert_eq!(entradas.len(), 2);
    assert_eq!(entradas[0].timestamp_us(), 0);
    assert_eq!(entradas[1].timestamp_us(), 0);
    assert_eq!(entradas[0].ordinal(), 40);
    assert_eq!(entradas[1].ordinal(), 41);
    assert_eq!(entradas[1].referencias(), &[10]);
}

#[test]
fn rejeita_regressao_temporal_sem_alterar_estado() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 1, 200_000, "clock", 1, vec![])
        .unwrap();
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Entrega, 2, 199_999, "clock", 2, vec![]),
        Err(TraceError::Regressao {
            atual: 200_000,
            solicitado: 199_999,
        })
    );
    assert_eq!(registro, antes);
}

#[test]
fn rejeita_dominio_diferente_sem_comparacao_e_preserva_registro() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 1, 100, "camera-clock", 1, vec![])
        .unwrap();
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Entrega, 2, 101, "control-clock", 2, vec![]),
        Err(TraceError::DominioIncomparavel {
            atual: "camera-clock".to_owned(),
            solicitado: "control-clock".to_owned(),
        })
    );
    assert_eq!(registro, antes);
}

#[test]
fn rejeita_id_duplicado_sem_alterar_estado() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 42, 100, "clock", 1, vec![])
        .unwrap();
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Entrega, 42, 101, "clock", 2, vec![]),
        Err(TraceError::DuplicadoId { id: 42 })
    );
    assert_eq!(registro, antes);
}

#[test]
fn rejeita_ordinal_duplicado_sem_alterar_estado() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 1, 100, "clock", 9, vec![])
        .unwrap();
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Entrega, 2, 100, "clock", 9, vec![]),
        Err(TraceError::DuplicadoOrdinal { ordinal: 9 })
    );
    assert_eq!(registro, antes);
}

#[test]
fn ordinais_devem_ser_estritamente_crescentes() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 1, 100, "clock", 9, vec![])
        .unwrap();
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Entrega, 2, 101, "clock", 8, vec![]),
        Err(TraceError::OrdinalNaoCrescente {
            atual: 9,
            solicitado: 8,
        })
    );
    assert_eq!(registro, antes);
}

#[test]
fn referencia_inexistente_apos_referencia_valida_identifica_id_invalido() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 1, 100, "clock", 1, vec![])
        .unwrap();
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Entrega, 2, 101, "clock", 2, vec![1, 999]),
        Err(TraceError::ReferenciaInexistente {
            id: 2,
            referencia: 999,
        })
    );
    assert_eq!(registro, antes);
}

#[test]
fn referencia_a_proprio_evento_e_futura_e_rejeitada_sem_mutacao() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 1, 100, "clock", 1, vec![])
        .unwrap();
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Entrega, 2, 101, "clock", 2, vec![2]),
        Err(TraceError::ReferenciaFutura { id: 2 })
    );
    assert_eq!(registro, antes);
}

#[test]
fn cadeia_causal_c7_preserva_origem_emissao_e_zero_de_rodas() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Entrega, 10, 1_000, "clock-logico", 1, vec![])
        .unwrap();
    registro
        .inserir(
            TraceEvent::Observacao(EstadoObservacao::Ausente),
            11,
            1_000,
            "clock-logico",
            2,
            vec![10],
        )
        .unwrap();
    registro
        .inserir(
            TraceEvent::StopRequest,
            12,
            1_010,
            "clock-logico",
            3,
            vec![11],
        )
        .unwrap();
    registro
        .inserir(
            TraceEvent::StopEmissao,
            13,
            1_020,
            "clock-logico",
            4,
            vec![12],
        )
        .unwrap();
    registro
        .inserir(
            TraceEvent::ZeroRodas,
            14,
            1_500,
            "clock-logico",
            5,
            vec![13],
        )
        .unwrap();

    let entradas = registro.eventos();
    assert_eq!(entradas.len(), 5);
    assert_eq!(entradas[0].evento(), &TraceEvent::Entrega);
    assert_eq!(
        entradas[1].evento(),
        &TraceEvent::Observacao(EstadoObservacao::Ausente)
    );
    assert_eq!(entradas[2].evento(), &TraceEvent::StopRequest);
    assert_eq!(entradas[3].evento(), &TraceEvent::StopEmissao);
    assert_eq!(entradas[4].evento(), &TraceEvent::ZeroRodas);
    assert_eq!(entradas[1].referencias(), &[10]);
    assert_eq!(entradas[2].referencias(), &[11]);
    assert_eq!(entradas[3].referencias(), &[12]);
    assert_eq!(entradas[4].referencias(), &[13]);
    assert_eq!(entradas[2].timestamp_us(), 1_010);
    assert_eq!(entradas[3].timestamp_us(), 1_020);
    assert_eq!(entradas[4].timestamp_us(), 1_500);
}

#[test]
fn tipos_do_oraculo_distinguem_observacao_e_autorizacao() {
    let estados = [
        EstadoObservacao::Valida,
        EstadoObservacao::Ausente,
        EstadoObservacao::Ambigua,
        EstadoObservacao::Invalida {
            motivo: "fixture_invalida".to_owned(),
        },
    ];
    let mut registro = TraceRegistro::novo();

    for (indice, estado) in estados.iter().cloned().enumerate() {
        let id = indice as u64 + 1;
        registro
            .inserir(TraceEvent::Observacao(estado), id, id, "clock", id, vec![])
            .unwrap();
    }

    for (entrada, estado) in registro.eventos().iter().zip(estados.iter()) {
        assert_eq!(
            entrada.evento(),
            &TraceEvent::Observacao(estado.clone()),
            "o payload da observação deve sobreviver ao round-trip",
        );
    }
    registro
        .inserir(
            TraceEvent::Autorizacao(ResultadoAutorizacao::Autorizada),
            5,
            5,
            "clock",
            5,
            vec![4],
        )
        .unwrap();
    registro
        .inserir(
            TraceEvent::Autorizacao(ResultadoAutorizacao::Bloqueada {
                motivo: "stop_pendente".to_owned(),
            }),
            6,
            6,
            "clock",
            6,
            vec![5],
        )
        .unwrap();

    assert_eq!(registro.eventos().len(), 6);
    assert_eq!(
        registro.eventos()[4].evento(),
        &TraceEvent::Autorizacao(ResultadoAutorizacao::Autorizada)
    );
    assert_eq!(
        registro.eventos()[5].evento(),
        &TraceEvent::Autorizacao(ResultadoAutorizacao::Bloqueada {
            motivo: "stop_pendente".to_owned(),
        })
    );
}

#[test]
fn registra_variantes_de_evento_do_fluxo_2c() {
    let eventos = [
        TraceEvent::StopAceite,
        TraceEvent::MoveAceito,
        TraceEvent::HeartbeatAceito,
        TraceEvent::HeartbeatEnvio,
        TraceEvent::ZeroLogico,
        TraceEvent::CorteLocal,
    ];
    let mut registro = TraceRegistro::novo();

    for (indice, evento) in eventos.into_iter().enumerate() {
        let id = indice as u64 + 1;
        registro
            .inserir(evento, id, id, "clock", id, vec![])
            .unwrap();
    }

    assert_eq!(registro.eventos().len(), 6);
    assert_eq!(registro.eventos()[0].evento(), &TraceEvent::StopAceite);
    assert_eq!(registro.eventos()[1].evento(), &TraceEvent::MoveAceito);
    assert_eq!(registro.eventos()[2].evento(), &TraceEvent::HeartbeatAceito);
    assert_eq!(registro.eventos()[3].evento(), &TraceEvent::HeartbeatEnvio);
    assert_eq!(registro.eventos()[4].evento(), &TraceEvent::ZeroLogico);
    assert_eq!(registro.eventos()[5].evento(), &TraceEvent::CorteLocal);
}

#[test]
fn timestamp_maximo_nao_faz_wrap_e_pode_repetir() {
    let mut registro = TraceRegistro::novo();
    registro
        .inserir(TraceEvent::Captura, 1, u64::MAX, "clock", 1, vec![])
        .unwrap();
    registro
        .inserir(TraceEvent::Entrega, 2, u64::MAX, "clock", 2, vec![1])
        .unwrap();

    assert_eq!(registro.ultimo_timestamp(), Some(u64::MAX));
    assert_eq!(registro.eventos()[1].timestamp_us(), u64::MAX);
    let antes = registro.clone();

    assert_eq!(
        registro.inserir(TraceEvent::Captura, 3, 0, "clock", 3, vec![]),
        Err(TraceError::Regressao {
            atual: u64::MAX,
            solicitado: 0,
        })
    );
    assert_eq!(
        registro, antes,
        "timestamp regressivo não pode alterar estado"
    );
}
