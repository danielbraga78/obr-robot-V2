//! Composição visual desktop com fixtures, fila e controle lógico simulados.
//! Não demonstra matriz visual, runtime ou hardware.

#[path = "fixtures/vision_2b.rs"]
pub mod vision_2b;

use obr_robot::control::fila::{EntradaObservacao, FilaObservacoes};
use obr_robot::control::seguimento::{AcaoLogica, PerfilSeguimento, Seguidor};
use obr_robot::control::temporal::{
    AutorizacaoSimulada, ContextoEvento, ControladorTemporal, EventoLacuna, PerfilTemporal,
};
use obr_robot::vision::geometria::{ConfigGeometria, estimar};
use obr_robot::vision::observacao::{DominioGeometria, Observacao, Payload};
use obr_robot::vision::pipeline::observar;
use obr_robot::vision::preparacao::{ConfigPreparacao, Roi, preparar};
use obr_robot::vision::quadro::{Envelope, EpocaFonte, Formato, Orientacao, QuadroEntrada};
use obr_robot::vision::segmentacao::{ConfigSegmentacao, ModoSegmentacao, segmentar};

const ROI_TESTE: Roi = Roi {
    x0: 100,
    y0: 200,
    largura: 440,
    altura: 280,
};
const DOMINIO: DominioGeometria = DominioGeometria {
    largura: 640,
    altura: 480,
    roi: ROI_TESTE,
    y_ref: 400,
};
const PREPARACAO: ConfigPreparacao = ConfigPreparacao {
    roi: Some(ROI_TESTE),
    y_ref: Some(400),
};
const LOCAL: ConfigSegmentacao = ConfigSegmentacao {
    modo: ModoSegmentacao::Local {
        raio: 4,
        vizinhanca: 8,
        contraste_min: 15.0,
    },
    fundo_min_ausencia: 0,
};
const GLOBAL: ConfigSegmentacao = ConfigSegmentacao {
    modo: ModoSegmentacao::Global { limiar: 120 },
    fundo_min_ausencia: 80,
};
const GEOMETRIA: ConfigGeometria = ConfigGeometria {
    largura_min: 5,
    largura_max: 100,
    y_inicio: 200,
    y_fim: 440,
    suporte_min: 3,
    deslocamento_max: 5,
    limiar_confianca: 0.5,
};

fn amostra(id: &str) -> vision_2b::Amostra {
    let seq = vision_2b::catalogo()
        .iter()
        .find(|seq| seq.id == id)
        .expect("sequência deve estar no catálogo");
    vision_2b::gerar(seq, 0).expect("fixture deve ser gerada")
}

fn envelope(amostra: &vision_2b::Amostra) -> Envelope {
    Envelope {
        epoca_fonte: EpocaFonte(amostra.quadro.envelope.epoca_fonte),
        timestamp_captura_us: amostra.quadro.envelope.timestamp_captura_us,
    }
}

fn entrada(amostra: &vision_2b::Amostra) -> QuadroEntrada<'_> {
    assert_eq!(amostra.quadro.formato, vision_2b::Formato::Gray8);
    assert_eq!(amostra.quadro.orientacao, vision_2b::Orientacao::Normal);
    QuadroEntrada {
        envelope: envelope(amostra),
        formato: Formato::Gray8,
        largura: amostra.quadro.largura,
        altura: amostra.quadro.altura,
        stride: amostra.quadro.stride,
        canais: amostra.quadro.canais,
        orientacao: Orientacao::Normal,
        dados: &amostra.quadro.dados,
    }
}

fn pipeline_manual(amostra: &vision_2b::Amostra, segmentacao: &ConfigSegmentacao) -> Observacao {
    let imagem = preparar(entrada(amostra), PREPARACAO).expect("preparação válida");
    assert_eq!(imagem.envelope(), envelope(amostra));
    let mascara = segmentar(&imagem, segmentacao).expect("segmentação válida");
    assert_eq!(mascara.dominio, DOMINIO);
    let observacao = Observacao {
        // A máscara não carrega envelope: a composição deve retê-lo da preparação.
        envelope: imagem.envelope(),
        payload: estimar(&mascara, &GEOMETRIA),
    };
    assert_eq!(
        observar(entrada(amostra), PREPARACAO, segmentacao, &GEOMETRIA),
        observacao,
        "composição manual deve concordar com a API real"
    );
    observacao
}

/// Fixture derivada do fundo 2B, com faixas verticais explícitas de cinco pixels.
/// Não representa uma geometria do catálogo nem uma imagem da pista.
fn faixas(origem: &vision_2b::Amostra, inicios: &[usize]) -> vision_2b::Amostra {
    let mut quadro = vision_2b::gerar_sem_linha().expect("fixture sem linha");
    quadro.quadro.envelope = origem.quadro.envelope;
    quadro.agora_us = origem.agora_us;
    for y in 200..480 {
        for &x in inicios {
            // Entre fundo_min_ausencia=80 e limiar=120: candidata sem resíduo.
            quadro.quadro.dados[y * 648 + x..y * 648 + x + 5].fill(100);
        }
    }
    quadro
}

fn contexto(agora_us: u64) -> ContextoEvento {
    ContextoEvento {
        agora_us,
        ativar_fonte: None,
        link_operacional: true,
        autorizacao: AutorizacaoSimulada::Concedida { parada_id: 1 },
        parada_tratada: Some(1),
        falha_local: false,
        configuracao_seguimento_valida: true,
        lacuna: EventoLacuna::Nenhum,
    }
}

fn publicar(fila: &mut FilaObservacoes, observacao: Observacao) {
    fila.publicar(EntradaObservacao {
        envelope: Some(observacao.envelope),
        dominio_comparavel: true,
        payload: observacao.payload,
    })
    .expect("fila deve aceitar observação");
}

/// Primeiro rearma com linha demonstravelmente válida; só então entrega o alvo.
/// Assim, STOP não pode ser atribuído apenas à ativação inicial que limpa a fila.
fn verificar_controle(amostra: &vision_2b::Amostra, observacao: Observacao, stop: bool) {
    let alvo = observacao.envelope;
    assert_eq!(alvo, envelope(amostra));
    let mut controlador = ControladorTemporal::novo(Some(PerfilTemporal {
        dominio: DOMINIO,
        limiar_confianca: 0.5,
        idade_maxima_us: 200_000,
    }));
    let mut fila = FilaObservacoes::nova(10);
    let mut ativacao = contexto(alvo.timestamp_captura_us - 2);
    ativacao.ativar_fonte = Some(alvo.epoca_fonte);
    {
        let inicial = controlador.evento(ativacao, &mut fila);
        assert_eq!(inicial.permissao.parada_id(), Some(1));
        assert!(inicial.estado.stop_pendente);
    }

    let mut aquecimento = faixas(amostra, &[320]);
    aquecimento.quadro.envelope.timestamp_captura_us -= 1;
    let valida = pipeline_manual(&aquecimento, &GLOBAL);
    assert!(
        matches!(valida.payload, Payload::Valida(_)),
        "a faixa única deve permitir o rearme: {valida:?}"
    );
    publicar(&mut fila, valida);
    {
        let rearmado = controlador.evento(contexto(alvo.timestamp_captura_us - 1), &mut fila);
        assert!(!rearmado.estado.stop_pendente);
        assert_eq!(
            rearmado.permissao.ativa().expect("rearme apto").envelope(),
            envelope(&aquecimento)
        );
    }

    publicar(&mut fila, observacao);
    let resultado = controlador.evento(contexto(amostra.agora_us), &mut fila);
    assert_eq!(resultado.estado.epoca, Some(alvo.epoca_fonte));
    assert_eq!(
        resultado.estado.marcador,
        Some(alvo.timestamp_captura_us),
        "o alvo deve ser elegível e efetivamente consumido"
    );
    assert_eq!(resultado.estado.stop_pendente, stop);
    let mut seguidor = Seguidor::novo(Some(PerfilSeguimento {
        k_erro: 0.01,
        k_angulo: 0.01,
        wz_max: 1.0,
        vx_nominal: 0.5,
        vx_min: 0.0,
        vx_max: 1.0,
        vx_sem_angulo: 0.3,
        vx_lacuna: 0.2,
        variacao_vx_por_s: 1.0,
    }));
    assert!(seguidor.perfil_valido());
    let acao = seguidor.decidir(amostra.agora_us, &resultado.permissao);
    if stop {
        assert_eq!(resultado.estado.ativa, None);
        assert_eq!(resultado.permissao.ativa(), None);
        assert_eq!(resultado.estado.parada_id, 2);
        assert_eq!(resultado.permissao.parada_id(), Some(2));
        assert_eq!(acao, AcaoLogica::Stop { parada_id: 2 });
    } else {
        let ativa = resultado.permissao.ativa().expect("linha aceita");
        assert_eq!(ativa.envelope(), alvo);
        assert_eq!(resultado.estado.ativa, Some(*ativa));
        assert_eq!(Payload::Valida(ativa.linha()), observacao.payload);
        let AcaoLogica::Movimento(comando) = acao else {
            panic!("esperado movimento lógico, recebido {acao:?}");
        };
        assert_eq!(comando.envelope, alvo);
    }
}

#[test]
fn pipeline_visual_c1_normal_caracteriza_ambiguidade() {
    let amostra = amostra("c1-normal");
    assert!(amostra.verdade.is_some(), "há linha na receita");
    let observacao = pipeline_manual(&amostra, &LOCAL);
    // Caracteriza uma limitação atual, não aprovação do seguimento de C1.
    assert_eq!(observacao.payload, Payload::Ambigua);
    verificar_controle(&amostra, observacao, true);
}

#[test]
fn pipeline_visual_c3_com_linha_nao_e_ausente() {
    let amostra = amostra("c3-normal");
    assert!(amostra.verdade.is_some(), "C3 não é fixture de ausência");
    let observacao = pipeline_manual(&amostra, &LOCAL);
    assert_eq!(observacao.payload, Payload::Ambigua);
    verificar_controle(&amostra, observacao, true);
}

#[test]
fn pipeline_visual_stop_ausente() {
    let amostra = vision_2b::gerar_sem_linha().expect("fixture sem linha");
    assert_eq!(amostra.verdade, None);
    let imagem = preparar(entrada(&amostra), PREPARACAO).expect("preparação válida");
    let mascara = segmentar(&imagem, &LOCAL).expect("segmentação válida");
    assert!(mascara.pixels.iter().all(|pixel| !pixel));
    assert!(!mascara.evidencia_residual);
    let observacao = pipeline_manual(&amostra, &LOCAL);
    assert_eq!(observacao.payload, Payload::Ausente);
    verificar_controle(&amostra, observacao, true);
}

#[test]
fn pipeline_visual_c2_ambigua_sem_afirmar_multiplas_trilhas() {
    let amostra = amostra("c2-esquerda-normal");
    assert!(amostra.verdade.is_some());
    let observacao = pipeline_manual(&amostra, &LOCAL);
    // Ambigua também pode vir de evidência residual; não prova múltiplas trilhas.
    assert_eq!(observacao.payload, Payload::Ambigua);
    verificar_controle(&amostra, observacao, true);
}

#[test]
fn pipeline_visual_ambiguidade_multiple_candidatos() {
    let amostra = faixas(&amostra("c1-normal"), &[200, 400]);
    let imagem = preparar(entrada(&amostra), PREPARACAO).expect("preparação válida");
    let mascara = segmentar(&imagem, &GLOBAL).expect("segmentação válida");
    assert!(!mascara.evidencia_residual);
    // Duas trilhas separadas, contínuas e de largura admitida em toda a faixa y.
    for y in GEOMETRIA.y_inicio..GEOMETRIA.y_fim {
        let inicio = ((y - ROI_TESTE.y0) * ROI_TESTE.largura) as usize;
        let linha = &mascara.pixels[inicio..inicio + ROI_TESTE.largura as usize];
        for (x, &pixel) in linha.iter().enumerate() {
            assert_eq!(
                pixel,
                (100..105).contains(&x) || (300..305).contains(&x),
                "máscara inesperada em x local={x}, y={y}"
            );
        }
    }
    let observacao = pipeline_manual(&amostra, &GLOBAL);
    assert_eq!(observacao.payload, Payload::Ambigua);
    verificar_controle(&amostra, observacao, true);
}

#[test]
fn pipeline_visual_envelope_preservado() {
    let mut amostra = faixas(&amostra("c1-normal"), &[320]);
    amostra.quadro.envelope.epoca_fonte = 37;
    amostra.quadro.envelope.timestamp_captura_us = 10_050_000;
    amostra.agora_us = 10_060_000;
    let observacao = pipeline_manual(&amostra, &GLOBAL);
    assert_eq!(observacao.envelope, envelope(&amostra));
    assert!(matches!(observacao.payload, Payload::Valida(_)));
    verificar_controle(&amostra, observacao, false);
}

#[test]
fn pipeline_observar_preserva_envelope_e_linha_valida() {
    use obr_robot::vision::observacao::LinhaValida;

    // Mesmo padrão sintético de pipeline_desktop: 16×12, stride 20,
    // fundo claro e faixa vertical x=9..12 dentro da ROI; padding preto.
    let mut dados = vec![0; 20 * 12];
    for y in 0..12 {
        dados[y * 20..y * 20 + 16].fill(220);
    }
    for y in 2..10 {
        dados[y * 20 + 9..y * 20 + 12].fill(100);
    }
    let envelope = Envelope {
        epoca_fonte: EpocaFonte(37),
        timestamp_captura_us: 10_050_000,
    };
    let observacao = observar(
        QuadroEntrada {
            envelope,
            formato: Formato::Gray8,
            largura: 16,
            altura: 12,
            stride: 20,
            canais: 1,
            orientacao: Orientacao::Normal,
            dados: &dados,
        },
        ConfigPreparacao {
            roi: Some(Roi {
                x0: 2,
                y0: 2,
                largura: 12,
                altura: 8,
            }),
            y_ref: Some(6),
        },
        &ConfigSegmentacao {
            modo: ModoSegmentacao::Global { limiar: 120 },
            fundo_min_ausencia: 80,
        },
        &ConfigGeometria {
            largura_min: 3,
            largura_max: 3,
            y_inicio: 2,
            y_fim: 10,
            suporte_min: 3,
            deslocamento_max: 1,
            limiar_confianca: 0.5,
        },
    );

    assert_eq!(observacao.envelope, envelope, "envelope original perdido");
    assert_eq!(
        observacao.payload,
        Payload::Valida(LinhaValida {
            x_centroide: 10.0,
            y_ref: 6,
            erro_lateral: 2,
            confianca: 1.0,
            angulo_graus: Some(0.0),
        }),
        "a faixa vertical deve produzir a geometria global esperada"
    );
}
