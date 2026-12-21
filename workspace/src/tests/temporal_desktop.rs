use obr_robot::control::fila::{EntradaObservacao, ErroFila, FilaObservacoes};
use obr_robot::control::temporal::{
    AutorizacaoSimulada, ContextoEvento, ControladorTemporal, EventoLacuna, PerfilTemporal,
};
use obr_robot::vision::observacao::{DominioGeometria, LinhaValida, MotivoInvalida, Payload};
use obr_robot::vision::preparacao::Roi;
use obr_robot::vision::quadro::{Envelope, EpocaFonte};

const EPOCA: EpocaFonte = EpocaFonte(41);
const OUTRA_EPOCA: EpocaFonte = EpocaFonte(42);
const MAX_IDADE_US: u64 = 200_000;

fn dominio() -> DominioGeometria {
    DominioGeometria {
        largura: 640,
        altura: 480,
        roi: Roi {
            x0: 100,
            y0: 200,
            largura: 440,
            altura: 280,
        },
        y_ref: 400,
    }
}

fn perfil() -> PerfilTemporal {
    PerfilTemporal {
        dominio: dominio(),
        limiar_confianca: 0.5,
        idade_maxima_us: MAX_IDADE_US,
    }
}

fn contexto(agora_us: u64) -> ContextoEvento {
    ContextoEvento {
        agora_us,
        ativar_fonte: None,
        link_operacional: true,
        autorizacao: AutorizacaoSimulada::Concedida { parada_id: 1 },
        parada_tratada: None,
        falha_local: false,
        configuracao_seguimento_valida: true,
        lacuna: EventoLacuna::Nenhum,
    }
}

fn entrada(epoca: EpocaFonte, captura_us: u64, payload: Payload) -> EntradaObservacao {
    EntradaObservacao {
        envelope: Some(Envelope {
            epoca_fonte: epoca,
            timestamp_captura_us: captura_us,
        }),
        dominio_comparavel: true,
        payload,
    }
}

fn valida() -> Payload {
    valida_com_confianca(0.5)
}

fn valida_com_confianca(confianca: f64) -> Payload {
    Payload::Valida(LinhaValida {
        x_centroide: 360.0,
        y_ref: 400,
        erro_lateral: 40,
        confianca,
        angulo_graus: None,
    })
}

fn controlador_pronto() -> (ControladorTemporal, FilaObservacoes) {
    let mut controlador = ControladorTemporal::novo(Some(perfil()));
    let mut fila = FilaObservacoes::nova(32);

    let mut ativacao = contexto(900_000);
    ativacao.ativar_fonte = Some(EPOCA);
    assert_eq!(
        (controlador.evento(ativacao, &mut fila).permissao).parada_id(),
        Some(1)
    );
    fila.publicar(entrada(EPOCA, 1_000_000, valida())).unwrap();
    let mut rearme = contexto(1_000_000);
    rearme.parada_tratada = Some(1);
    rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert!(
        ((controlador.evento(rearme, &mut fila).permissao)
            .ativa()
            .is_some())
    );
    (controlador, fila)
}

#[test]
fn fifo_corte_ordinais_capacidade_e_limpeza() {
    let mut fila = FilaObservacoes::nova(2);
    let primeiro = fila.publicar(entrada(EPOCA, 10, Payload::Ausente)).unwrap();
    let lote = fila.retirar_lote();
    assert_eq!(lote.len(), 1);
    assert_eq!(lote[0].ordinal, primeiro);

    let segundo = fila.publicar(entrada(EPOCA, 11, Payload::Ambigua)).unwrap();
    let terceiro = fila
        .publicar(entrada(
            EPOCA,
            12,
            Payload::Invalida {
                motivo: MotivoInvalida::PayloadMalformado,
            },
        ))
        .unwrap();
    assert!(matches!(
        fila.publicar(entrada(EPOCA, 13, Payload::Ausente)),
        Err(ErroFila::Capacidade)
    ));
    assert_eq!(
        fila.retirar_lote()
            .iter()
            .map(|entrega| entrega.ordinal)
            .collect::<Vec<_>>(),
        vec![segundo, terceiro]
    );

    fila.publicar(entrada(EPOCA, 14, Payload::Ausente)).unwrap();
    fila.limpar();
    let depois_da_limpeza = fila.publicar(entrada(EPOCA, 15, Payload::Ausente)).unwrap();
    assert!(
        depois_da_limpeza > terceiro,
        "limpar não pode reiniciar ordinais"
    );

    let mut sem_capacidade = FilaObservacoes::nova(0);
    assert!(matches!(
        sem_capacidade.publicar(entrada(EPOCA, 16, Payload::Ausente)),
        Err(ErroFila::Capacidade)
    ));
}

#[test]
fn negativa_antes_da_valida_mesmo_carimbo_nao_libera_stop() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_050_000, Payload::Ausente))
        .unwrap();
    fila.publicar(entrada(EPOCA, 1_050_000, valida())).unwrap();

    let resultado = controlador.evento(contexto(1_100_000), &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_050_000));
    assert!(resultado.estado.ativa.is_none());
    assert_eq!((resultado.permissao).parada_id(), Some(2));
    assert!(resultado.estado.stop_pendente);
}

#[test]
fn permissao_expoe_instante_exato_do_evento_emissor() {
    let (mut controlador, mut fila) = controlador_pronto();
    let resultado = controlador.evento(contexto(1_100_000), &mut fila);

    assert!(resultado.permissao.ativa().is_some());
    assert_eq!(resultado.permissao.evento_us(), 1_100_000);
}

#[test]
fn valida_antes_da_negativa_mesmo_carimbo_mantem_primeira_elegivel() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_050_000, valida())).unwrap();
    fila.publicar(entrada(EPOCA, 1_050_000, Payload::Ausente))
        .unwrap();

    let resultado = controlador.evento(contexto(1_100_000), &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_050_000));
    assert_eq!(
        resultado
            .estado
            .ativa
            .unwrap()
            .envelope()
            .timestamp_captura_us,
        1_050_000
    );
    assert!(((resultado.permissao).ativa().is_some()));
}

#[test]
fn ordinal_fifo_prevalece_sobre_timestamp_decrescente() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_075_000, valida())).unwrap();
    fila.publicar(entrada(EPOCA, 1_050_000, Payload::Ausente))
        .unwrap();

    let resultado = controlador.evento(contexto(1_100_000), &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_075_000));
    assert_eq!(
        resultado
            .estado
            .ativa
            .unwrap()
            .envelope()
            .timestamp_captura_us,
        1_075_000
    );
    assert!(((resultado.permissao).ativa().is_some()));
}

#[test]
fn ativacao_limpa_entregas_pendentes_antes_do_corte_do_lote() {
    let mut controlador = ControladorTemporal::novo(Some(perfil()));
    let mut fila = FilaObservacoes::nova(4);
    fila.publicar(entrada(EPOCA, 10, valida())).unwrap();
    let mut ativacao = contexto(10);
    ativacao.ativar_fonte = Some(EPOCA);
    assert_eq!(
        (controlador.evento(ativacao, &mut fila).permissao).parada_id(),
        Some(1)
    );

    let sem_entrega_antiga = controlador.evento(contexto(11), &mut fila);
    assert_eq!(sem_entrega_antiga.estado.marcador, None);
    assert!(sem_entrega_antiga.estado.ativa.is_none());
}

#[test]
fn revogacao_e_valida_crescente_no_mesmo_lote_atualizam_m_sem_cancelar_stop() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_050_000, Payload::Ausente))
        .unwrap();
    fila.publicar(entrada(EPOCA, 1_075_000, valida())).unwrap();

    let resultado = controlador.evento(contexto(1_100_000), &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_075_000));
    assert_eq!(
        resultado
            .estado
            .ativa
            .unwrap()
            .envelope()
            .timestamp_captura_us,
        1_075_000
    );
    assert_eq!((resultado.permissao).parada_id(), Some(2));
}

#[test]
fn expiracao_precede_entrega_e_fronteira_de_idade_e_estrita() {
    let (mut controlador, mut fila) = controlador_pronto();
    let antes = controlador.evento(contexto(1_199_999), &mut fila);
    assert!(((antes.permissao).ativa().is_some()));

    fila.publicar(entrada(EPOCA, 1_199_999, valida())).unwrap();
    let no_limite = controlador.evento(contexto(1_200_000), &mut fila);
    assert_eq!(no_limite.estado.marcador, Some(1_199_999));
    assert_eq!((no_limite.permissao).parada_id(), Some(2));
    assert!(
        no_limite.estado.ativa.is_some(),
        "entrega fresca pode atualizar ativa sem cancelar STOP"
    );

    let vencida = controlador.evento(contexto(1_400_000), &mut fila);
    assert!(vencida.estado.ativa.is_none());
    assert_eq!(vencida.estado.marcador, Some(1_199_999));
    assert_eq!((vencida.permissao).parada_id(), Some(2));
}

#[test]
fn descartes_temporais_ocorrem_antes_de_inspecionar_payload_e_nao_renovam() {
    let (mut controlador, mut fila) = controlador_pronto();
    let captura_ativa = controlador
        .evento(contexto(1_050_000), &mut fila)
        .estado
        .ativa
        .unwrap()
        .envelope()
        .timestamp_captura_us;
    let invalida_com_nan = Payload::Valida(LinhaValida {
        x_centroide: f64::NAN,
        y_ref: 400,
        erro_lateral: 40,
        confianca: 0.5,
        angulo_graus: None,
    });

    for item in [
        EntradaObservacao {
            envelope: None,
            dominio_comparavel: true,
            payload: invalida_com_nan,
        },
        EntradaObservacao {
            envelope: Some(Envelope {
                epoca_fonte: OUTRA_EPOCA,
                timestamp_captura_us: 1_040_000,
            }),
            dominio_comparavel: true,
            payload: invalida_com_nan,
        },
        EntradaObservacao {
            envelope: Some(Envelope {
                epoca_fonte: EPOCA,
                timestamp_captura_us: 1_100_001,
            }),
            dominio_comparavel: true,
            payload: invalida_com_nan,
        },
        entrada(EPOCA, 1_000_000, invalida_com_nan),
        entrada(EPOCA, 999_999, invalida_com_nan),
        EntradaObservacao {
            envelope: Some(Envelope {
                epoca_fonte: EPOCA,
                timestamp_captura_us: 1_040_000,
            }),
            dominio_comparavel: false,
            payload: invalida_com_nan,
        },
    ] {
        fila.publicar(item).unwrap();
    }
    let resultado = controlador.evento(contexto(1_050_000), &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_000_000));
    assert_eq!(
        resultado
            .estado
            .ativa
            .unwrap()
            .envelope()
            .timestamp_captura_us,
        captura_ativa
    );
    assert!(((resultado.permissao).ativa().is_some()));

    fila.publicar(entrada(EPOCA, 1_050_001, invalida_com_nan))
        .unwrap();
    let nova_invalida = controlador.evento(contexto(1_050_001), &mut fila);
    assert_eq!(nova_invalida.estado.marcador, Some(1_050_001));
    assert_eq!(nova_invalida.estado.ativa, None);
    assert_eq!((nova_invalida.permissao).parada_id(), Some(2));
}

#[test]
fn amostra_expirada_nao_avanca_m_nem_revoga_ativa_ainda_fresca() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_010_000, Payload::Ausente))
        .unwrap();
    assert_eq!(
        (controlador.evento(contexto(1_010_000), &mut fila).permissao).parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_090_000, valida())).unwrap();
    let resultado = controlador.evento(contexto(1_300_000), &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_010_000));
    assert!(resultado.estado.ativa.is_none());
    assert_eq!((resultado.permissao).parada_id(), Some(2));
}

#[test]
fn nova_epoca_limpa_m_mas_reconexao_preserva_epoca_e_m() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut ativacao = contexto(1_100_000);
    ativacao.ativar_fonte = Some(OUTRA_EPOCA);
    assert_eq!(
        (controlador.evento(ativacao, &mut fila).permissao).parada_id(),
        Some(2)
    );
    assert_eq!(
        controlador
            .evento(contexto(1_110_000), &mut fila)
            .estado
            .marcador,
        None
    );

    fila.publicar(entrada(OUTRA_EPOCA, 1_120_000, valida()))
        .unwrap();
    let mut aceite = contexto(1_120_000);
    aceite.parada_tratada = Some(2);
    aceite.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert!(
        ((controlador.evento(aceite, &mut fila).permissao)
            .ativa()
            .is_some())
    );
    let mut ainda_autorizado = contexto(1_130_000);
    ainda_autorizado.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    let marcador = controlador
        .evento(ainda_autorizado, &mut fila)
        .estado
        .marcador;

    let mut desconectado = contexto(1_140_000);
    desconectado.link_operacional = false;
    assert_eq!(
        (controlador.evento(desconectado, &mut fila).permissao).parada_id(),
        Some(3)
    );
    let apos_queda = controlador.evento(contexto(1_150_000), &mut fila);
    assert_eq!(apos_queda.estado.epoca, Some(OUTRA_EPOCA));
    assert_eq!(apos_queda.estado.marcador, marcador);
    assert_eq!(apos_queda.estado.parada_id, 3);
}

#[test]
fn id_antigo_e_captura_anterior_ao_bloqueio_nao_liberam_parada_corrente() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut queda = contexto(1_100_000);
    queda.link_operacional = false;
    assert_eq!(
        (controlador.evento(queda, &mut fila).permissao).parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_100_000, valida())).unwrap();
    let mut tentativa_antiga = contexto(1_110_000);
    tentativa_antiga.parada_tratada = Some(1);
    tentativa_antiga.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(
        (controlador.evento(tentativa_antiga, &mut fila).permissao).parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_120_000, valida())).unwrap();
    let mut rearme = contexto(1_120_000);
    rearme.parada_tratada = Some(2);
    rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert!(
        ((controlador.evento(rearme, &mut fila).permissao)
            .ativa()
            .is_some())
    );
}

#[test]
fn bloqueios_coalescem_id_e_instante_e_retomada_exige_observacao_nova() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut queda = contexto(1_100_000);
    queda.link_operacional = false;
    let resultado_queda = controlador.evento(queda, &mut fila);
    assert_eq!(resultado_queda.permissao.parada_id(), Some(2));
    assert_eq!(resultado_queda.estado.bloqueio_desde_us, Some(1_100_000));

    fila.publicar(entrada(EPOCA, 1_120_000, valida())).unwrap();
    let mut ainda_desconectado = contexto(1_150_000);
    ainda_desconectado.link_operacional = false;
    let repetida = controlador.evento(ainda_desconectado, &mut fila);
    assert_eq!((repetida.permissao).parada_id(), Some(2));
    assert_eq!(repetida.estado.bloqueio_desde_us, Some(1_100_000));
    assert_eq!(repetida.estado.marcador, Some(1_120_000));

    let mut rearme = contexto(1_160_000);
    rearme.parada_tratada = Some(2);
    rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert!(
        ((controlador.evento(rearme, &mut fila).permissao)
            .ativa()
            .is_some())
    );
}

#[test]
fn segunda_queda_de_link_invalida_captura_aceita_antes_da_borda() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut queda_inicial = contexto(1_100_000);
    queda_inicial.link_operacional = false;
    assert_eq!(
        controlador
            .evento(queda_inicial, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_120_000, valida())).unwrap();
    let mut quadro_offline = contexto(1_120_000);
    quadro_offline.link_operacional = false;
    let durante_primeira_queda = controlador.evento(quadro_offline, &mut fila);
    assert_eq!(durante_primeira_queda.estado.marcador, Some(1_120_000));
    assert_eq!(durante_primeira_queda.permissao.parada_id(), Some(2));

    // O link sobe sem o rearme correto e cai outra vez: a mesma parada mantém
    // seu ID, mas a captura anterior à nova borda deixa de ser suficiente.
    let link_restaurado_sem_rearme = contexto(1_125_000);
    assert_eq!(
        controlador
            .evento(link_restaurado_sem_rearme, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );
    let mut segunda_queda = contexto(1_130_000);
    segunda_queda.link_operacional = false;
    let depois_da_borda = controlador.evento(segunda_queda, &mut fila);
    assert_eq!(depois_da_borda.permissao.parada_id(), Some(2));
    assert_eq!(depois_da_borda.estado.parada_id, 2);
    assert_eq!(depois_da_borda.estado.bloqueio_desde_us, Some(1_130_000));
    assert_eq!(depois_da_borda.estado.marcador, Some(1_120_000));

    let mut tentativa_sem_quadro = contexto(1_140_000);
    tentativa_sem_quadro.parada_tratada = Some(2);
    tentativa_sem_quadro.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert_eq!(
        controlador
            .evento(tentativa_sem_quadro, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_150_000, valida())).unwrap();
    let mut nova_captura = contexto(1_150_000);
    nova_captura.parada_tratada = Some(2);
    nova_captura.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert!(
        controlador
            .evento(nova_captura, &mut fila)
            .permissao
            .ativa()
            .is_some()
    );
}

#[test]
fn link_persistentemente_offline_nao_renova_bloqueio_a_cada_evento() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut queda = contexto(1_100_000);
    queda.link_operacional = false;
    controlador.evento(queda, &mut fila);

    fila.publicar(entrada(EPOCA, 1_120_000, valida())).unwrap();
    let mut ainda_offline = contexto(1_120_000);
    ainda_offline.link_operacional = false;
    let com_quadro = controlador.evento(ainda_offline, &mut fila);
    assert_eq!(com_quadro.estado.bloqueio_desde_us, Some(1_100_000));
    assert_eq!(com_quadro.estado.marcador, Some(1_120_000));

    ainda_offline.agora_us = 1_130_000;
    let repetido = controlador.evento(ainda_offline, &mut fila);
    assert_eq!(repetido.permissao.parada_id(), Some(2));
    assert_eq!(repetido.estado.bloqueio_desde_us, Some(1_100_000));

    let mut retomada = contexto(1_140_000);
    retomada.parada_tratada = Some(2);
    retomada.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert!(
        controlador
            .evento(retomada, &mut fila)
            .permissao
            .ativa()
            .is_some()
    );
}

#[test]
fn revogacao_de_autorizacao_nova_invalida_captura_anterior() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut revogada = contexto(1_100_000);
    revogada.autorizacao = AutorizacaoSimulada::Revogada;
    assert_eq!(
        controlador
            .evento(revogada, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_120_000, valida())).unwrap();
    let mut ainda_revogada = contexto(1_120_000);
    ainda_revogada.autorizacao = AutorizacaoSimulada::Revogada;
    assert_eq!(
        controlador
            .evento(ainda_revogada, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    let mut grant_antigo = contexto(1_125_000);
    grant_antigo.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(
        controlador
            .evento(grant_antigo, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    let mut nova_revogacao = contexto(1_130_000);
    nova_revogacao.autorizacao = AutorizacaoSimulada::Revogada;
    let depois_da_revogacao = controlador.evento(nova_revogacao, &mut fila);
    assert_eq!(depois_da_revogacao.permissao.parada_id(), Some(2));
    assert_eq!(
        depois_da_revogacao.estado.bloqueio_desde_us,
        Some(1_130_000)
    );

    let mut rearme_sem_novo_quadro = contexto(1_140_000);
    rearme_sem_novo_quadro.parada_tratada = Some(2);
    rearme_sem_novo_quadro.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert_eq!(
        controlador
            .evento(rearme_sem_novo_quadro, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_150_000, valida())).unwrap();
    let mut novo_quadro = contexto(1_150_000);
    novo_quadro.parada_tratada = Some(2);
    novo_quadro.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert!(
        controlador
            .evento(novo_quadro, &mut fila)
            .permissao
            .ativa()
            .is_some()
    );
}

#[test]
fn nova_falha_local_invalida_captura_aceita_antes_da_falha() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut falha_inicial = contexto(1_100_000);
    falha_inicial.falha_local = true;
    assert_eq!(
        controlador
            .evento(falha_inicial, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_120_000, valida())).unwrap();
    falha_inicial.agora_us = 1_120_000;
    let durante_falha = controlador.evento(falha_inicial, &mut fila);
    assert_eq!(durante_falha.estado.marcador, Some(1_120_000));
    assert_eq!(durante_falha.permissao.parada_id(), Some(2));

    let mut falha_resolvida = contexto(1_125_000);
    assert_eq!(
        controlador
            .evento(falha_resolvida, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );
    falha_inicial.agora_us = 1_130_000;
    let nova_falha = controlador.evento(falha_inicial, &mut fila);
    assert_eq!(nova_falha.permissao.parada_id(), Some(2));
    assert_eq!(nova_falha.estado.bloqueio_desde_us, Some(1_130_000));

    falha_resolvida.agora_us = 1_140_000;
    falha_resolvida.parada_tratada = Some(2);
    falha_resolvida.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert_eq!(
        controlador
            .evento(falha_resolvida, &mut fila)
            .permissao
            .parada_id(),
        Some(2)
    );

    fila.publicar(entrada(EPOCA, 1_150_000, valida())).unwrap();
    falha_resolvida.agora_us = 1_150_000;
    assert!(
        controlador
            .evento(falha_resolvida, &mut fila)
            .permissao
            .ativa()
            .is_some()
    );
}

#[test]
fn primeiro_carimbo_zero_e_fresco_mas_nao_ignora_rearme() {
    let mut controlador = ControladorTemporal::novo(Some(perfil()));
    let mut fila = FilaObservacoes::nova(4);
    let mut ativacao = contexto(0);
    ativacao.ativar_fonte = Some(EPOCA);
    assert_eq!(
        (controlador.evento(ativacao, &mut fila).permissao).parada_id(),
        Some(1)
    );

    fila.publicar(entrada(EPOCA, 0, valida())).unwrap();
    let em_zero = controlador.evento(contexto(0), &mut fila);
    assert_eq!(em_zero.estado.marcador, Some(0));
    assert!(em_zero.estado.ativa.is_some());
    assert_eq!((em_zero.permissao).parada_id(), Some(1));

    fila.publicar(entrada(EPOCA, 1, valida())).unwrap();
    let mut rearme = contexto(1);
    rearme.parada_tratada = Some(1);
    rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert!(
        ((controlador.evento(rearme, &mut fila).permissao)
            .ativa()
            .is_some())
    );
}

#[test]
fn falha_local_e_bloquear_falha_preservam_m_e_nao_drenam_fila() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut falha = contexto(1_050_000);
    falha.falha_local = true;
    let bloqueado = controlador.evento(falha, &mut fila);
    assert_eq!((bloqueado.permissao).parada_id(), Some(2));
    assert_eq!(bloqueado.estado.marcador, Some(1_000_000));

    fila.publicar(entrada(EPOCA, 1_060_000, valida())).unwrap();
    let resultado = controlador.bloquear_falha(1_050_000);
    assert_eq!((resultado.permissao).parada_id(), Some(2));
    assert_eq!(resultado.estado.marcador, Some(1_000_000));
    assert!(resultado.estado.ativa.is_none());

    let mut rearme = contexto(1_060_000);
    rearme.parada_tratada = Some(2);
    rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    let retomada = controlador.evento(rearme, &mut fila);
    assert!(((retomada.permissao).ativa().is_some()));
    assert_eq!(retomada.estado.marcador, Some(1_060_000));
}

#[test]
fn perfil_invalido_nao_avanca_m_mesmo_com_valida() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut invalido = perfil();
    invalido.idade_maxima_us = 0;
    controlador.definir_perfil(Some(invalido));
    fila.publicar(entrada(EPOCA, 1_050_000, valida())).unwrap();

    let resultado = controlador.evento(contexto(1_100_000), &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_000_000));
    assert_eq!(resultado.estado.ativa, None);
    assert_eq!((resultado.permissao).parada_id(), Some(2));
}

#[test]
fn troca_de_limiar_revoga_ativa_preserva_m_e_exige_nova_linha_compativel() {
    let (mut controlador, mut fila) = controlador_pronto();
    let mut perfil_estrito = perfil();
    perfil_estrito.limiar_confianca = 0.8;
    controlador.definir_perfil(Some(perfil_estrito));

    let apos_troca = controlador.evento(contexto(1_050_000), &mut fila);
    assert_eq!((apos_troca.permissao).parada_id(), Some(2));
    assert_eq!(
        apos_troca.estado.marcador,
        Some(1_000_000),
        "troca de perfil não reinicia M"
    );
    assert!(
        apos_troca.estado.ativa.is_none(),
        "ativa validada sob o perfil anterior é revogada"
    );

    fila.publicar(entrada(EPOCA, 1_060_000, valida_com_confianca(0.5)))
        .unwrap();
    let antiga_confianca = controlador.evento(contexto(1_060_000), &mut fila);
    assert_eq!((antiga_confianca.permissao).parada_id(), Some(2));
    assert_eq!(antiga_confianca.estado.marcador, Some(1_060_000));
    assert!(
        antiga_confianca.estado.ativa.is_none(),
        "confiança abaixo do novo perfil não instala ativa"
    );

    fila.publicar(entrada(EPOCA, 1_070_000, valida_com_confianca(0.8)))
        .unwrap();
    let mut rearme = contexto(1_070_000);
    rearme.parada_tratada = Some(2);
    rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    let retomada = controlador.evento(rearme, &mut fila);
    assert!(((retomada.permissao).ativa().is_some()));
    assert_eq!(retomada.estado.marcador, Some(1_070_000));
}

#[test]
fn configuracao_de_seguimento_invalida_tambem_congela_m() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_050_000, valida())).unwrap();
    let mut evento = contexto(1_100_000);
    evento.configuracao_seguimento_valida = false;

    let resultado = controlador.evento(evento, &mut fila);
    assert_eq!(resultado.estado.marcador, Some(1_000_000));
    assert_eq!(resultado.estado.ativa, None);
    assert_eq!((resultado.permissao).parada_id(), Some(2));
}

#[test]
fn evento_de_lacuna_requer_valida_nova_e_fecha_apos_100_ms() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_050_000, valida())).unwrap();
    let mut inicio = contexto(1_100_000);
    inicio.lacuna = EventoLacuna::Inicio;
    let durante = controlador.evento(inicio, &mut fila);
    assert!(((durante.permissao).ativa().is_some() && (durante.permissao).lacuna_reduzida()));

    let sem_nova = controlador.evento(contexto(1_200_000), &mut fila);
    assert_eq!((sem_nova.permissao).parada_id(), Some(2));

    fila.publicar(entrada(EPOCA, 1_210_000, valida())).unwrap();
    let mut encerrar = contexto(1_210_000);
    encerrar.lacuna = EventoLacuna::Encerrar;
    let mut rearme = encerrar;
    rearme.parada_tratada = Some(2);
    rearme.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    assert_eq!(
        (controlador.evento(rearme, &mut fila).permissao).parada_id(),
        Some(2)
    );
    let mut rearme_posterior = contexto(1_220_000);
    rearme_posterior.parada_tratada = Some(2);
    rearme_posterior.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 2 };
    let retomada = controlador.evento(rearme_posterior, &mut fila);
    assert!(retomada.permissao.ativa().is_some());
    assert!(!retomada.permissao.lacuna_reduzida());
}

#[test]
fn janela_de_lacuna_fecha_estritamente_depois_de_100_ms() {
    let (mut controlador, mut fila) = controlador_pronto();
    fila.publicar(entrada(EPOCA, 1_050_000, valida())).unwrap();
    let mut inicio = contexto(1_100_000);
    inicio.lacuna = EventoLacuna::Inicio;
    controlador.evento(inicio, &mut fila);

    fila.publicar(entrada(EPOCA, 1_150_000, valida())).unwrap();
    let mut no_limite = contexto(1_200_000);
    let janela_aberta = controlador.evento(no_limite, &mut fila);
    assert!(janela_aberta.permissao.ativa().is_some());
    assert!(janela_aberta.permissao.lacuna_reduzida());

    fila.publicar(entrada(EPOCA, 1_200_000, valida())).unwrap();
    no_limite.agora_us = 1_201_000;
    assert_eq!(
        (controlador.evento(no_limite, &mut fila).permissao).parada_id(),
        Some(2)
    );
}

#[test]
fn sem_epoca_ativa_e_reuso_de_epoca_bloqueiam() {
    let mut controlador = ControladorTemporal::novo(Some(perfil()));
    let mut fila = FilaObservacoes::nova(4);
    fila.publicar(entrada(EPOCA, 1, valida())).unwrap();
    let sem_fonte = controlador.evento(contexto(1), &mut fila).permissao;
    assert!(sem_fonte.is_bloqueada() || sem_fonte.parada_id().is_some());

    let mut ativacao = contexto(2);
    ativacao.ativar_fonte = Some(EPOCA);
    assert_eq!(
        (controlador.evento(ativacao, &mut fila).permissao).parada_id(),
        Some(1)
    );
    let mut reutilizacao = contexto(3);
    reutilizacao.ativar_fonte = Some(EPOCA);
    let resultado = controlador.evento(reutilizacao, &mut fila);
    assert!((resultado.permissao).is_bloqueada());
    assert_eq!(resultado.estado.epoca, Some(EPOCA));
    assert_eq!(resultado.estado.marcador, None);
}

#[test]
fn relogio_regrediu_bloqueia_permanentemente_sem_resetar_m() {
    let (mut controlador, mut fila) = controlador_pronto();
    let marcador = controlador
        .evento(contexto(1_100_000), &mut fila)
        .estado
        .marcador;
    let regressao = controlador.evento(contexto(1_099_999), &mut fila);
    assert!((regressao.permissao).is_bloqueada());
    assert_eq!(regressao.estado.marcador, marcador);
    assert!(regressao.estado.ativa.is_none());
    assert!((controlador.evento(contexto(1_200_000), &mut fila).permissao).is_bloqueada());
}

#[test]
fn lote_e_cortado_antes_de_publicacao_reentrante() {
    // O corte é validado diretamente pela FIFO: o lote corrente não cresce após a retirada.
    let mut fila = FilaObservacoes::nova(4);
    fila.publicar(entrada(EPOCA, 1, Payload::Ausente)).unwrap();
    let lote_corrente = fila.retirar_lote();
    fila.publicar(entrada(EPOCA, 2, Payload::Ausente)).unwrap();
    assert_eq!(lote_corrente.len(), 1);
    assert_eq!(fila.retirar_lote().len(), 1);
}
