//! Oráculo estritamente de referência para os critérios C7 em fixtures locais.
//! Não valida produção, protocolo real, hardware, frenagem ou tempo de execução.
//!
//! Evidência ausente/inconsistente nunca é sucesso. Os testes usam apenas eventos
//! em memória e integram os metadados, domínio e referências do trace 2C existente.

#[path = "fixtures/oracle_2c.rs"]
mod fixture;

use fixture::{
    EstadoObservacaoC7, EventoOracleC7, FormatoQuadro, MotivoC7, OracleResultado, ProtecaoC7,
    QuadroEstrutural, RegistroOracleC7,
};

const DOMINIO: &str = "clock-logico";
const SID: u64 = 7;
const STOP_CORRELACAO: u64 = 99;
const ID_CONFIRM: u64 = 1;
const ID_ENABLE: u64 = 2;
const ID_MOVE: u64 = 3;
const ID_CAPTURE: u64 = 4;
const ID_DELIVERY: u64 = 5;
const ID_OBSERVATION: u64 = 6;
const ID_AFTER_PREFIX: u64 = 7;
const T0: u64 = 1_000_000;

fn inserir(
    registro: &mut RegistroOracleC7,
    evento: EventoOracleC7,
    id: u64,
    timestamp_us: u64,
    ordinal: u64,
    referencias: &[u64],
) -> Result<(), fixture::OracleError> {
    registro.inserir(
        evento,
        id,
        timestamp_us,
        DOMINIO,
        ordinal,
        referencias.to_vec(),
    )
}

fn quadro_valido() -> EventoOracleC7 {
    EventoOracleC7::Captura(QuadroEstrutural {
        epoca_fonte: "fonte-1".to_owned(),
        timestamp_captura_us: 975_000,
        formato: FormatoQuadro::Gray8,
        largura: 4,
        altura: 2,
        stride: 4,
        canais: 1,
        comprimento_dados: 8,
    })
}

fn movimento_nao_zero() -> EventoOracleC7 {
    EventoOracleC7::MoveAceito {
        sid: SID,
        q: 3,
        geracao: 1,
        vx: 100,
        wz: 0,
        roda_esquerda: 100,
        roda_direita: 100,
    }
}

fn prefixo_c7(
    registro: &mut RegistroOracleC7,
    move_us: u64,
    quadro: EventoOracleC7,
    movimento: EventoOracleC7,
) {
    prefixo_c7_com_estado(
        registro,
        700_000,
        move_us,
        quadro,
        movimento,
        EstadoObservacaoC7::Ausente,
    );
}

fn prefixo_c7_com_confirm(
    registro: &mut RegistroOracleC7,
    confirm_us: u64,
    move_us: u64,
    quadro: EventoOracleC7,
    movimento: EventoOracleC7,
) {
    prefixo_c7_com_estado(
        registro,
        confirm_us,
        move_us,
        quadro,
        movimento,
        EstadoObservacaoC7::Ausente,
    );
}

fn prefixo_c7_com_estado(
    registro: &mut RegistroOracleC7,
    confirm_us: u64,
    move_us: u64,
    quadro: EventoOracleC7,
    movimento: EventoOracleC7,
    estado: EstadoObservacaoC7,
) {
    inserir(
        registro,
        EventoOracleC7::ConfirmAceito { sid: SID, q: 1 },
        ID_CONFIRM,
        confirm_us,
        1,
        &[],
    )
    .unwrap();
    inserir(
        registro,
        EventoOracleC7::EnableAceito {
            sid: SID,
            q: 2,
            geracao: 1,
        },
        ID_ENABLE,
        confirm_us + 10_000,
        2,
        &[ID_CONFIRM],
    )
    .unwrap();
    inserir(registro, movimento, ID_MOVE, move_us, 3, &[ID_ENABLE]).unwrap();
    inserir(registro, quadro, ID_CAPTURE, 975_000, 4, &[]).unwrap();
    inserir(
        registro,
        EventoOracleC7::Entrega,
        ID_DELIVERY,
        T0,
        5,
        &[ID_CAPTURE],
    )
    .unwrap();
    inserir(
        registro,
        EventoOracleC7::Observacao(estado),
        ID_OBSERVATION,
        T0,
        6,
        &[ID_DELIVERY],
    )
    .unwrap();
}

fn trace_c7(
    move_us: u64,
    stop_emitir_offset_us: u64,
    stop_aceitar_offset_us: u64,
    heartbeat_us: Option<u64>,
    local_cut_us: Option<u64>,
    zero_offset_us: u64,
) -> RegistroOracleC7 {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        move_us,
        quadro_valido(),
        movimento_nao_zero(),
    );
    let mut ordinal = ID_AFTER_PREFIX;
    if let Some(timestamp_us) = heartbeat_us {
        inserir(
            &mut registro,
            EventoOracleC7::HeartbeatAceito { sid: SID, q: 4 },
            ID_AFTER_PREFIX,
            timestamp_us,
            ordinal,
            &[ID_CONFIRM],
        )
        .unwrap();
        ordinal += 1;
    }

    let request_id = if heartbeat_us.is_some() {
        ID_AFTER_PREFIX + 1
    } else {
        ID_AFTER_PREFIX
    };
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        request_id,
        T0,
        ordinal,
        &[ID_OBSERVATION],
    )
    .unwrap();
    ordinal += 1;

    if let Some(timestamp_us) = local_cut_us {
        let local_id = request_id + 1;
        inserir(
            &mut registro,
            EventoOracleC7::CorteLocal,
            local_id,
            timestamp_us,
            ordinal,
            &[ID_MOVE],
        )
        .unwrap();
        ordinal += 1;
    }

    let emission_id = request_id + u64::from(local_cut_us.is_some()) + 1;
    let accept_id = emission_id + 1;
    let logical_zero_id = accept_id + 1;
    let wheel_zero_id = logical_zero_id + 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        emission_id,
        T0 + stop_emitir_offset_us,
        ordinal,
        &[request_id],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        accept_id,
        T0 + stop_aceitar_offset_us,
        ordinal,
        &[emission_id],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        logical_zero_id,
        T0 + stop_aceitar_offset_us + 1,
        ordinal,
        &[accept_id],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        wheel_zero_id,
        T0 + zero_offset_us,
        ordinal,
        &[logical_zero_id],
    )
    .unwrap();
    registro
}

#[test]
fn c7_aceita_fronteiras_exatas_e_cadeia_causal_completa() {
    let registro = trace_c7(T0 - 50_000, 50_000, 50_010, None, None, 500_000);

    assert_eq!(registro.validar_c7(), OracleResultado::SucessoNominal);
    assert_eq!(registro.t0_us(), Some(T0));
    assert_eq!(registro.t_stop_us(), Some(T0 + 50_000));
    assert_eq!(registro.t_zero_us(), Some(T0 + 500_000));

    let trace = registro.trace();
    assert_eq!(trace.dominio(), Some(DOMINIO));
    assert_eq!(trace.eventos()[4].referencias(), &[ID_CAPTURE]);
    assert_eq!(trace.eventos()[5].referencias(), &[ID_DELIVERY]);
}

#[test]
fn c7_rejeita_emissao_um_microssegundo_alem_do_limite() {
    let registro = trace_c7(T0 - 50_000, 50_001, 50_010, None, None, 500_000);

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::PrazoEmissaoExcedido)
    );
}

#[test]
fn c7_rejeita_zero_das_rodas_um_microssegundo_alem_do_limite() {
    let registro = trace_c7(T0 - 50_000, 20, 30, None, None, 500_001);

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::PrazoZeroRodasExcedido)
    );
}

#[test]
fn c7_move_sem_enable_aceito_permanece_indeterminado() {
    let mut registro = RegistroOracleC7::novo();
    inserir(
        &mut registro,
        EventoOracleC7::ConfirmAceito { sid: SID, q: 1 },
        ID_CONFIRM,
        700_000,
        1,
        &[],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::MoveAceito {
            sid: SID,
            q: 2,
            geracao: 1,
            vx: 100,
            wz: 0,
            roda_esquerda: 100,
            roda_direita: 100,
        },
        ID_MOVE,
        800_000,
        2,
        &[ID_CONFIRM],
    )
    .unwrap();
    inserir(&mut registro, quadro_valido(), ID_CAPTURE, 975_000, 3, &[]).unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::Entrega,
        ID_DELIVERY,
        T0,
        4,
        &[ID_CAPTURE],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::Observacao(EstadoObservacaoC7::Ausente),
        ID_OBSERVATION,
        T0,
        5,
        &[ID_DELIVERY],
    )
    .unwrap();

    assert_eq!(registro.validar_c7(), OracleResultado::Indeterminado);
}

#[test]
fn c7_nao_confunde_pedido_aceite_zero_logico_e_zero_das_rodas() {
    let mut sem_zero_rodas = RegistroOracleC7::novo();
    prefixo_c7(
        &mut sem_zero_rodas,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    inserir(
        &mut sem_zero_rodas,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0,
        ID_AFTER_PREFIX,
        &[ID_OBSERVATION],
    )
    .unwrap();
    inserir(
        &mut sem_zero_rodas,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        T0 + 20,
        ID_AFTER_PREFIX + 1,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();
    inserir(
        &mut sem_zero_rodas,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        T0 + 30,
        ID_AFTER_PREFIX + 2,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    inserir(
        &mut sem_zero_rodas,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 3,
        T0 + 31,
        ID_AFTER_PREFIX + 3,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    assert_eq!(sem_zero_rodas.validar_c7(), OracleResultado::Indeterminado);

    let mut incompleto = RegistroOracleC7::novo();
    inserir(
        &mut incompleto,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        1,
        T0,
        1,
        &[],
    )
    .unwrap();
    assert_eq!(incompleto.validar_c7(), OracleResultado::Indeterminado);
}

#[test]
fn c7_rejeita_referencia_causal_ausente_ou_incorreta() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0,
        ID_AFTER_PREFIX,
        &[],
    )
    .unwrap();

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta)
    );
}

#[test]
fn c7_rejeita_cadeia_stop_duplicada_ambigua() {
    let mut registro = trace_c7(T0 - 50_000, 20, 30, None, None, 500_000);
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 5,
        T0 + 500_001,
        ID_AFTER_PREFIX + 5,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta)
    );
}

#[test]
fn c7_expira_lease_no_empate_antes_de_processar_stop_aceito() {
    // MOVE em T0-149990; STOP aceito em T0+10: exatamente 150 ms.
    let registro = trace_c7(T0 - 149_990, 0, 10, None, None, 500_000);

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::LeaseExpirada)
    );
}

#[test]
fn c7_heartbeat_renova_sessao_mas_nao_lease() {
    let registro = trace_c7(T0 - 149_990, 0, 10, Some(T0), None, 500_000);

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::LeaseExpirada)
    );
}

#[test]
fn c7_expira_sessao_em_400_ms_antes_do_stop_aceito() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7_com_confirm(
        &mut registro,
        T0 + 10 - 400_000,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0,
        ID_AFTER_PREFIX,
        &[ID_OBSERVATION],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        T0,
        ID_AFTER_PREFIX + 1,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        T0 + 10,
        ID_AFTER_PREFIX + 2,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::SessaoExpirada)
    );
}

#[test]
fn c7_corte_local_e_protecao_concorrente_nao_sucesso_nominal() {
    let registro = trace_c7(T0 - 50_000, 20, 30, None, Some(T0 + 10), 500_000);

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::CorteLocal)
    );
}

#[test]
fn c7_corte_local_sem_emissao_e_protecao_separada() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    inserir(
        &mut registro,
        EventoOracleC7::CorteLocal,
        ID_AFTER_PREFIX,
        T0 + 10,
        ID_AFTER_PREFIX,
        &[ID_MOVE],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 1,
        T0 + 11,
        ID_AFTER_PREFIX + 1,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();

    assert_eq!(registro.t_stop_us(), None);
    assert_eq!(registro.t_zero_us(), Some(T0 + 11));
    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::CorteLocal)
    );
}

#[test]
fn c7_quadro_com_layout_invalido_e_rejeitado() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        EventoOracleC7::Captura(QuadroEstrutural {
            comprimento_dados: 7,
            ..match quadro_valido() {
                EventoOracleC7::Captura(quadro) => quadro,
                _ => unreachable!(),
            }
        }),
        movimento_nao_zero(),
    );

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::QuadroEstruturalInvalido)
    );
}

#[test]
fn c7_saida_inicial_zero_nao_prova_precondicao_de_movimento() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        EventoOracleC7::MoveAceito {
            sid: SID,
            q: 3,
            geracao: 1,
            vx: 0,
            wz: 0,
            roda_esquerda: 0,
            roda_direita: 0,
        },
    );

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::MovimentoInicialNaoDemonstrado)
    );
}

#[test]
fn c7_dominio_incomparavel_e_rejeitado_sem_mutacao_do_trace() {
    let mut registro = RegistroOracleC7::novo();
    let antes = registro.trace().len();
    let erro = registro
        .inserir(
            EventoOracleC7::ConfirmAceito { sid: SID, q: 1 },
            1,
            700_000,
            "clock-de-parede",
            1,
            Vec::new(),
        )
        .unwrap_err();

    assert_eq!(erro, fixture::OracleError::DominioC7Invalido);
    assert_eq!(registro.trace().len(), antes);
    assert_eq!(registro.trace().dominio(), None);
}

#[test]
fn c7_regressao_temporal_nao_e_saturada_para_zero() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    let antes = registro.trace().len();
    let erro = inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0 - 1,
        ID_AFTER_PREFIX,
        &[ID_OBSERVATION],
    )
    .unwrap_err();

    assert!(matches!(erro, fixture::OracleError::Trace(_)));
    assert_eq!(registro.trace().len(), antes);
    assert_eq!(registro.validar_c7(), OracleResultado::Indeterminado);
}

#[test]
fn c7_expiracao_de_sessao_pode_ser_evitada_por_heartbeat_atual_aceito() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    inserir(
        &mut registro,
        EventoOracleC7::HeartbeatAceito { sid: SID, q: 4 },
        ID_AFTER_PREFIX,
        T0,
        ID_AFTER_PREFIX,
        &[ID_CONFIRM],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        T0,
        ID_AFTER_PREFIX + 1,
        &[ID_OBSERVATION],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        T0 + 20,
        ID_AFTER_PREFIX + 2,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 3,
        T0 + 30,
        ID_AFTER_PREFIX + 3,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 4,
        T0 + 31,
        ID_AFTER_PREFIX + 4,
        &[ID_AFTER_PREFIX + 3],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 5,
        T0 + 500_000,
        ID_AFTER_PREFIX + 5,
        &[ID_AFTER_PREFIX + 4],
    )
    .unwrap();

    assert_eq!(registro.validar_c7(), OracleResultado::SucessoNominal);
}

#[test]
fn c7_rejeita_observacao_que_nao_seja_ausente() {
    for estado in [
        EstadoObservacaoC7::Valida,
        EstadoObservacaoC7::Ambigua,
        EstadoObservacaoC7::Invalida {
            motivo: "quadro_invalido".to_owned(),
        },
    ] {
        let mut registro = RegistroOracleC7::novo();
        prefixo_c7_com_estado(
            &mut registro,
            700_000,
            T0 - 50_000,
            quadro_valido(),
            movimento_nao_zero(),
            estado,
        );
        assert_eq!(
            registro.validar_c7(),
            OracleResultado::Rejeitado(MotivoC7::ObservacaoNaoAusente)
        );
    }
}

#[test]
fn c7_rejeita_formato_que_nao_seja_gray8() {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        EventoOracleC7::Captura(QuadroEstrutural {
            epoca_fonte: "fonte-1".to_owned(),
            timestamp_captura_us: 975_000,
            formato: FormatoQuadro::Outro,
            largura: 4,
            altura: 2,
            stride: 4,
            canais: 1,
            comprimento_dados: 8,
        }),
        movimento_nao_zero(),
    );

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::QuadroEstruturalInvalido)
    );
}

// --- Testes de reprodução de hipóteses contraditórias (C7) ---

/// A precedência temporal prova concorrência, não que o corte causou o zero:
/// ZeroLogico ainda referencia StopAceite, e não CorteLocal.
#[test]
fn c7_corte_local_apos_stop_aceite_antes_de_zero_nao_e_nominal() {
    let registro = corte_antes_de_zero(40, 50);
    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::CorteLocal)
    );
}

#[test]
fn c7_corte_no_mesmo_timestamp_do_zero_com_ordinal_anterior_e_concorrente() {
    let registro = corte_antes_de_zero(500_000, 500_000);
    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::CorteLocal)
    );
}

fn corte_antes_de_zero(corte_offset_us: u64, zero_logico_offset_us: u64) -> RegistroOracleC7 {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    let mut ordinal = ID_AFTER_PREFIX;
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0,
        ordinal,
        &[ID_OBSERVATION],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        T0 + 20,
        ordinal,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        T0 + 30,
        ordinal,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    ordinal += 1;
    // CorteLocal depois do aceite, antes do zero.
    inserir(
        &mut registro,
        EventoOracleC7::CorteLocal,
        ID_AFTER_PREFIX + 3,
        T0 + corte_offset_us,
        ordinal,
        &[ID_MOVE],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 4,
        T0 + zero_logico_offset_us,
        ordinal,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 5,
        T0 + 500_000,
        ordinal,
        &[ID_AFTER_PREFIX + 4],
    )
    .unwrap();

    registro
}

/// Um corte posterior não desfaz a cadeia nominal já demonstrada.
#[test]
fn c7_corte_local_apos_zero_nominal_nao_invalida_retroativamente() {
    let registro = corte_apos_zero(
        600_000,
        ID_AFTER_PREFIX + 3,
        STOP_CORRELACAO,
        STOP_CORRELACAO,
    );
    assert_eq!(registro.validar_c7(), OracleResultado::SucessoNominal);
}

#[test]
fn c7_corte_no_mesmo_timestamp_do_zero_com_ordinal_posterior_preserva_nominal() {
    let registro = corte_apos_zero(
        500_000,
        ID_AFTER_PREFIX + 3,
        STOP_CORRELACAO,
        STOP_CORRELACAO,
    );
    assert_eq!(registro.validar_c7(), OracleResultado::SucessoNominal);
}

#[test]
fn c7_corte_posterior_nao_supre_vinculo_causal_do_zero() {
    let registro = corte_apos_zero(
        600_000,
        ID_AFTER_PREFIX + 2,
        STOP_CORRELACAO,
        STOP_CORRELACAO,
    );
    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::CausalidadeAusenteOuIncorreta)
    );
}

#[test]
fn c7_rejeita_correlacao_divergente_na_emissao_e_no_aceite() {
    for (emissao, aceite) in [
        (STOP_CORRELACAO + 1, STOP_CORRELACAO),
        (STOP_CORRELACAO, STOP_CORRELACAO + 1),
    ] {
        let registro = corte_apos_zero(600_000, ID_AFTER_PREFIX + 3, emissao, aceite);
        assert_eq!(
            registro.validar_c7(),
            OracleResultado::Rejeitado(MotivoC7::CorrelacaoStopDivergente)
        );
    }
}

fn corte_apos_zero(
    corte_offset_us: u64,
    referencia_zero: u64,
    correlacao_emissao: u64,
    correlacao_aceite: u64,
) -> RegistroOracleC7 {
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    let mut ordinal = ID_AFTER_PREFIX;
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0,
        ordinal,
        &[ID_OBSERVATION],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: correlacao_emissao,
        },
        ID_AFTER_PREFIX + 1,
        T0 + 20,
        ordinal,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: correlacao_aceite,
        },
        ID_AFTER_PREFIX + 2,
        T0 + 30,
        ordinal,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 3,
        T0 + 40,
        ordinal,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 4,
        T0 + 500_000,
        ordinal,
        &[referencia_zero],
    )
    .unwrap();
    ordinal += 1;
    // CorteLocal depois do zero rodas.
    inserir(
        &mut registro,
        EventoOracleC7::CorteLocal,
        ID_AFTER_PREFIX + 5,
        T0 + corte_offset_us,
        ordinal,
        &[ID_MOVE],
    )
    .unwrap();

    registro
}

/// Lease vence exatamente no instante do StopAceite (idade_lease == PRAZO_LEASE_US).
/// O vencimento usa >= e e tratado antes da mensagem no empate (1A 3.1).
#[test]
fn c7_lease_vence_exatamente_no_stop_aceite() {
    // MOVE em T0 - 150_000; STOP aceito em T0 + 0 -> idade_lease = 150_000 == PRAZO_LEASE_US.
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7(
        &mut registro,
        T0 - 150_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0,
        ID_AFTER_PREFIX,
        &[ID_OBSERVATION],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        T0,
        ID_AFTER_PREFIX + 1,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        T0,
        ID_AFTER_PREFIX + 2,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 3,
        T0 + 1,
        ID_AFTER_PREFIX + 3,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 4,
        T0 + 100,
        ID_AFTER_PREFIX + 4,
        &[ID_AFTER_PREFIX + 3],
    )
    .unwrap();

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::LeaseExpirada)
    );
}

/// Sessao vence exatamente no instante do StopAceite (idade_sessao == PRAZO_SESSAO_US).
#[test]
fn c7_sessao_vence_exatamente_no_stop_aceite() {
    // Confirm em T0 - 400_000; STOP aceito em T0 + 0 -> idade_sessao = 400_000 == PRAZO_SESSAO_US.
    let mut registro = RegistroOracleC7::novo();
    prefixo_c7_com_confirm(
        &mut registro,
        T0 - 400_000,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        T0,
        ID_AFTER_PREFIX,
        &[ID_OBSERVATION],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        T0,
        ID_AFTER_PREFIX + 1,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        T0,
        ID_AFTER_PREFIX + 2,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 3,
        T0 + 1,
        ID_AFTER_PREFIX + 3,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 4,
        T0 + 100,
        ID_AFTER_PREFIX + 4,
        &[ID_AFTER_PREFIX + 3],
    )
    .unwrap();

    assert_eq!(
        registro.validar_c7(),
        OracleResultado::ProtecaoConcorrente(ProtecaoC7::SessaoExpirada)
    );
}

/// Múltiplas observacoes Ausente elegiveis: o t0 deve ser o da primeira observacao
/// na ordem FIFO de ordinal (1B 7), e nao a ultima.
#[test]
fn c7_multiplas_observacoes_ausente_usa_primeira_ordinal() {
    let mut registro = RegistroOracleC7::novo();
    // Primeira observacao Ausente em T0 (ordinal 6).
    prefixo_c7(
        &mut registro,
        T0 - 50_000,
        quadro_valido(),
        movimento_nao_zero(),
    );
    // Segunda observacao Ausente em T0 + 10_000 (ordinal 7), mesmo envelope de entrega.
    inserir(
        &mut registro,
        EventoOracleC7::Observacao(EstadoObservacaoC7::Ausente),
        ID_AFTER_PREFIX,
        T0 + 10_000,
        7,
        &[ID_DELIVERY],
    )
    .unwrap();

    let mut ordinal = 8;
    // StopSolicitado depois da segunda observacao (timestamp nao decrescente no trace).
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        T0 + 10_000,
        ordinal,
        &[ID_OBSERVATION],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        T0 + 50_001,
        ordinal,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 3,
        T0 + 50_010,
        ordinal,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 4,
        T0 + 50_011,
        ordinal,
        &[ID_AFTER_PREFIX + 3],
    )
    .unwrap();
    ordinal += 1;
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 5,
        T0 + 100_000,
        ordinal,
        &[ID_AFTER_PREFIX + 4],
    )
    .unwrap();

    // t0 deve ser o timestamp da primeira observacao Ausente (T0), nao a segunda.
    assert_eq!(registro.t0_us(), Some(T0));
    // A emissao de parada excede o limite de 50 ms apos t0 (T0 + 50_001 > T0 + 50_000).
    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::PrazoEmissaoExcedido)
    );
}

/// Overflow de T0: quando t0 esta proximo de u64::MAX, t0.checked_add(LIMITE_*)
/// deve retornar None em vez de fazer wrap silencioso (AritmeticaTemporalInrepresentavel).
#[test]
fn c7_overflow_t0_proximo_de_u64_max() {
    let registro = trace_proximo_do_maximo(u64::MAX - 1000);
    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::AritmeticaTemporalInrepresentavel)
    );
}

#[test]
fn c7_overflow_apenas_no_limite_de_zero_500_ms() {
    let t0 = u64::MAX - 100_000;
    assert_eq!(t0.checked_add(50_000), Some(u64::MAX - 50_000));
    assert_eq!(t0.checked_add(500_000), None);
    let registro = trace_proximo_do_maximo(t0);
    assert_eq!(
        registro.validar_c7(),
        OracleResultado::Rejeitado(MotivoC7::AritmeticaTemporalInrepresentavel)
    );
}

fn trace_proximo_do_maximo(t0_max: u64) -> RegistroOracleC7 {
    let mut registro = RegistroOracleC7::novo();
    // Captura primeiro (timestamp 975_000, menor que T0_MAX) para nao causar regressao.
    inserir(&mut registro, quadro_valido(), ID_CAPTURE, 975_000, 1, &[]).unwrap();
    // Confirm proximo do StopAceite para nao expirar a sessao antes do checked_add.
    inserir(
        &mut registro,
        EventoOracleC7::ConfirmAceito { sid: SID, q: 1 },
        ID_CONFIRM,
        t0_max - 100,
        2,
        &[],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::EnableAceito {
            sid: SID,
            q: 2,
            geracao: 1,
        },
        ID_ENABLE,
        t0_max - 90,
        3,
        &[ID_CONFIRM],
    )
    .unwrap();
    inserir(
        &mut registro,
        movimento_nao_zero(),
        ID_MOVE,
        t0_max - 80,
        4,
        &[ID_ENABLE],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::Entrega,
        ID_DELIVERY,
        t0_max,
        6,
        &[ID_CAPTURE],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::Observacao(EstadoObservacaoC7::Ausente),
        ID_OBSERVATION,
        t0_max,
        7,
        &[ID_DELIVERY],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopSolicitado {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX,
        t0_max,
        8,
        &[ID_OBSERVATION],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopEmissao {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 1,
        t0_max + 20,
        9,
        &[ID_AFTER_PREFIX],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::StopAceite {
            correlacao: STOP_CORRELACAO,
        },
        ID_AFTER_PREFIX + 2,
        t0_max + 30,
        10,
        &[ID_AFTER_PREFIX + 1],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroLogico { vx: 0, wz: 0 },
        ID_AFTER_PREFIX + 3,
        t0_max + 40,
        11,
        &[ID_AFTER_PREFIX + 2],
    )
    .unwrap();
    inserir(
        &mut registro,
        EventoOracleC7::ZeroRodas {
            esquerda: 0,
            direita: 0,
        },
        ID_AFTER_PREFIX + 4,
        t0_max + 500,
        12,
        &[ID_AFTER_PREFIX + 3],
    )
    .unwrap();

    registro
}
