// Contratos: plano T9 e FASE-1D-CASOS-E-METRICAS.md, seções Visão/Tempo de ciclo.
// Importação direta: não altera support/mod.rs nem cria o avaliador ausente.
#[path = "support/metricas.rs"]
mod metricas;

use metricas::{StatusEnsaio, avaliar_ciclos, avaliar_visao};
use obr_robot::vision::observacao::{
    DominioGeometria, LinhaValida, MotivoInvalida, Observacao, Payload,
};
use obr_robot::vision::preparacao::Roi;
use obr_robot::vision::quadro::{Envelope, EpocaFonte};
use std::time::Duration;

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

// O erro lateral é dado explícito da fixture, não calculado pelo avaliador.
fn linha(x: f64, erro_lateral: i64) -> LinhaValida {
    LinhaValida {
        x_centroide: x,
        y_ref: 400,
        erro_lateral,
        confianca: 0.5,
        angulo_graus: None,
    }
}

fn observacao(payload: Payload, indice: usize) -> Option<Observacao> {
    Some(Observacao {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(9),
            timestamp_captura_us: 1_000_000 + indice as u64 * 33_333,
        },
        payload,
    })
}

fn janela(linha: LinhaValida) -> Vec<Option<Observacao>> {
    (0..20)
        .map(|i| observacao(Payload::Valida(linha), i))
        .collect()
}

#[test]
fn vinte_acertos_e_vinte_erros_no_limite_15_aprovam() {
    for (x, erro) in [(320.0, 0), (335.0, 15), (305.0, -15)] {
        assert!(matches!(
            avaliar_visao(&janela(linha(x, erro)), &[320; 20], dominio(), 0.5),
            StatusEnsaio::Aprovado
        ));
    }
}

#[test]
fn denominador_20_nao_filtra_pico_30_nem_31_em_qualquer_posicao() {
    for indice in 0..20 {
        for (x, erro, aprova) in [
            (350.0, 30, true),
            (290.0, -30, true),
            (351.0, 31, false),
            (289.0, -31, false),
        ] {
            let mut resultados = janela(linha(335.0, 15));
            resultados[indice] = observacao(Payload::Valida(linha(x, erro)), indice);
            let status = avaliar_visao(&resultados, &[320; 20], dominio(), 0.5);
            if aprova {
                assert!(matches!(status, StatusEnsaio::Aprovado), "i={indice}");
            } else {
                assert!(matches!(status, StatusEnsaio::Reprovado), "i={indice}");
            }
        }
    }
}

#[test]
fn uma_violacao_entre_16_e_29_tambem_aprova_sem_exigir_pico_30() {
    for (x, erro) in [(336.0, 16), (304.0, -16), (349.0, 29), (291.0, -29)] {
        let mut resultados = janela(linha(320.0, 0));
        resultados[7] = observacao(Payload::Valida(linha(x, erro)), 7);
        assert!(matches!(
            avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
            StatusEnsaio::Aprovado
        ));
    }
}

#[test]
fn duas_violacoes_de_15_reprovam_mesmo_com_media_e_pico_baixos() {
    let mut resultados = janela(linha(320.0, 0));
    resultados[0] = observacao(Payload::Valida(linha(336.0, 16)), 0);
    resultados[19] = observacao(Payload::Valida(linha(304.0, -16)), 19);
    assert!(matches!(
        avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
        StatusEnsaio::Reprovado
    ));
}

#[test]
fn ausencia_e_todas_as_variantes_nao_validas_reprovam_sem_reduzir_denominador() {
    for indice in 0..20 {
        for payload in [
            None,
            Some(Payload::Ausente),
            Some(Payload::Ambigua),
            Some(Payload::Invalida {
                motivo: MotivoInvalida::NaoFinito,
            }),
        ] {
            let mut resultados = janela(linha(320.0, 0));
            resultados[indice] = payload.and_then(|p| observacao(p, indice));
            assert!(
                matches!(
                    avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
                    StatusEnsaio::Reprovado
                ),
                "i={indice}, payload={payload:?}"
            );
        }
    }
}

#[test]
fn c2_erro_de_estimacao_nao_e_erro_lateral_do_robo() {
    for (x, erro, verdade) in [(360.0, 40, 360), (280.0, -40, 280)] {
        assert!(matches!(
            avaliar_visao(&janela(linha(x, erro)), &[verdade; 20], dominio(), 0.5),
            StatusEnsaio::Aprovado
        ));
    }
    // Erro lateral zero não salva uma estimativa 40 px longe da verdade.
    assert!(matches!(
        avaliar_visao(&janela(linha(320.0, 0)), &[360; 20], dominio(), 0.5),
        StatusEnsaio::Reprovado
    ));
}

#[test]
fn usa_verdade_individual_por_indice_sem_ordenar_ou_usar_apenas_primeira() {
    let verdades: Vec<u32> = (0..20).map(|i| 200 + i * 10).collect();
    let resultados: Vec<_> = verdades
        .iter()
        .enumerate()
        .map(|(i, &x)| observacao(Payload::Valida(linha(f64::from(x), i64::from(x) - 320)), i))
        .collect();
    assert!(matches!(
        avaliar_visao(&resultados, &verdades, dominio(), 0.5),
        StatusEnsaio::Aprovado
    ));
    let mut invertidas = verdades;
    invertidas.reverse();
    assert!(matches!(
        avaliar_visao(&resultados, &invertidas, dominio(), 0.5),
        StatusEnsaio::Reprovado
    ));
}

#[test]
fn erro_visual_usa_coluna_quantizada_com_limites_inclusivos() {
    let mut resultados = janela(linha(335.49, 15)); // quantiza 335: erro 15.
    resultados[0] = observacao(Payload::Valida(linha(336.0, 16)), 0);
    assert!(matches!(
        avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
        StatusEnsaio::Aprovado
    ));
    resultados[1] = observacao(Payload::Valida(linha(335.5, 16)), 1);
    assert!(matches!(
        avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
        StatusEnsaio::Reprovado
    ));
}

#[test]
fn quantidades_invalidas_nao_sao_reprovacao_do_detector() {
    for (n_resultados, n_verdades) in [
        (0, 0),
        (19, 20),
        (20, 19),
        (21, 20),
        (20, 21),
        (19, 19),
        (21, 21),
    ] {
        let resultados: Vec<_> = (0..n_resultados)
            .map(|i| observacao(Payload::Valida(linha(320.0, 0)), i))
            .collect();
        assert!(matches!(
            avaliar_visao(&resultados, &vec![320; n_verdades], dominio(), 0.5),
            StatusEnsaio::Invalido
        ));
    }
}

#[test]
fn verdade_fora_do_quadro_ou_roi_invalida_o_ensaio() {
    for indice in 0..20 {
        for x in [0, 99, 540, 639, 640, u32::MAX] {
            let mut verdades = [320; 20];
            verdades[indice] = x;
            assert!(matches!(
                avaliar_visao(&janela(linha(320.0, 0)), &verdades, dominio(), 0.5),
                StatusEnsaio::Invalido
            ));
        }
    }
}

#[test]
fn bordas_da_roi_sao_globais_e_inclusivas_na_ultima_coluna() {
    for (x, erro, verdade) in [(100.0, -220, 100), (539.0, 219, 539)] {
        assert!(matches!(
            avaliar_visao(&janela(linha(x, erro)), &[verdade; 20], dominio(), 0.5),
            StatusEnsaio::Aprovado
        ));
    }
}

#[test]
fn dominio_e_limiar_invalidos_invalidam_a_montagem() {
    let base = dominio();
    for d in [
        DominioGeometria { largura: 0, ..base },
        DominioGeometria { altura: 0, ..base },
        DominioGeometria { y_ref: 199, ..base },
        DominioGeometria { y_ref: 480, ..base },
        DominioGeometria {
            roi: Roi {
                largura: 0,
                ..base.roi
            },
            ..base
        },
        DominioGeometria {
            roi: Roi {
                altura: 0,
                ..base.roi
            },
            ..base
        },
        DominioGeometria {
            roi: Roi {
                x0: 639,
                largura: 2,
                ..base.roi
            },
            ..base
        },
        DominioGeometria {
            roi: Roi {
                y0: 479,
                altura: 2,
                ..base.roi
            },
            ..base
        },
        DominioGeometria {
            roi: Roi {
                x0: u32::MAX,
                largura: 2,
                ..base.roi
            },
            ..base
        },
        DominioGeometria {
            roi: Roi {
                y0: u32::MAX,
                altura: 2,
                ..base.roi
            },
            ..base
        },
    ] {
        assert!(matches!(
            avaliar_visao(&janela(linha(320.0, 0)), &[320; 20], d, 0.5),
            StatusEnsaio::Invalido
        ));
    }
    for limiar in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.01, 1.01] {
        assert!(matches!(
            avaliar_visao(&janela(linha(320.0, 0)), &[320; 20], base, limiar),
            StatusEnsaio::Invalido
        ));
    }
}

#[test]
fn payload_declarado_valido_mas_malformado_reprova_nao_invalida_fixture() {
    let base = linha(320.0, 0);
    for defeituosa in [
        LinhaValida {
            x_centroide: f64::NAN,
            ..base
        },
        LinhaValida {
            x_centroide: f64::INFINITY,
            ..base
        },
        LinhaValida {
            x_centroide: -1.0,
            ..base
        },
        LinhaValida {
            x_centroide: 640.0,
            ..base
        },
        LinhaValida {
            x_centroide: 99.0,
            erro_lateral: -221,
            ..base
        },
        LinhaValida {
            x_centroide: 540.0,
            erro_lateral: 220,
            ..base
        },
        LinhaValida {
            erro_lateral: 1,
            ..base
        },
        LinhaValida { y_ref: 399, ..base },
        LinhaValida {
            confianca: 0.499,
            ..base
        },
        LinhaValida {
            confianca: -0.1,
            ..base
        },
        LinhaValida {
            confianca: 1.1,
            ..base
        },
        LinhaValida {
            confianca: f64::NAN,
            ..base
        },
        LinhaValida {
            confianca: f64::INFINITY,
            ..base
        },
        LinhaValida {
            angulo_graus: Some(f64::NAN),
            ..base
        },
        LinhaValida {
            angulo_graus: Some(f64::INFINITY),
            ..base
        },
        LinhaValida {
            angulo_graus: Some(90.0),
            ..base
        },
    ] {
        let mut resultados = janela(base);
        resultados[19] = observacao(Payload::Valida(defeituosa), 19);
        assert!(matches!(
            avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
            StatusEnsaio::Reprovado
        ));
    }
}

#[test]
fn t9_angulo_menos_90_em_uma_das_vinte_observacoes_reprova() {
    // Contrato 1B: o domínio (-90,90) exclui também a fronteira negativa.
    for indice in 0..20 {
        let mut resultados = janela(linha(320.0, 0));
        let defeituosa = LinhaValida {
            angulo_graus: Some(-90.0),
            ..linha(320.0, 0)
        };
        resultados[indice] = observacao(Payload::Valida(defeituosa), indice);
        assert_eq!(
            avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
            StatusEnsaio::Reprovado,
            "i={indice}, angulo=-90"
        );
    }
}

#[test]
fn t9_angulo_mais_90_em_uma_das_vinte_observacoes_reprova() {
    for indice in 0..20 {
        let mut resultados = janela(linha(320.0, 0));
        let defeituosa = LinhaValida {
            angulo_graus: Some(90.0),
            ..linha(320.0, 0)
        };
        resultados[indice] = observacao(Payload::Valida(defeituosa), indice);
        assert_eq!(
            avaliar_visao(&resultados, &[320; 20], dominio(), 0.5),
            StatusEnsaio::Reprovado,
            "i={indice}, angulo=90"
        );
    }
}

#[test]
fn t9_angulo_imediatamente_dentro_das_fronteiras_aprova() {
    // Vizinhos representáveis em f64, sem arredondar de volta às fronteiras.
    let acima_de_menos_90 = f64::from_bits((-90.0_f64).to_bits() - 1);
    let abaixo_de_mais_90 = f64::from_bits(90.0_f64.to_bits() - 1);
    for angulo in [acima_de_menos_90, -89.999, 89.999, abaixo_de_mais_90] {
        assert!(angulo > -90.0 && angulo < 90.0);
        let valida = LinhaValida {
            angulo_graus: Some(angulo),
            ..linha(320.0, 0)
        };
        assert_eq!(
            avaliar_visao(&janela(valida), &[320; 20], dominio(), 0.5),
            StatusEnsaio::Aprovado,
            "angulo={angulo:?}"
        );
    }
}

#[test]
fn confianca_no_limiar_e_angulo_opcional_nao_reprovam() {
    for (confianca, limiar) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
        for angulo in [None, Some(0.0), Some(45.0), Some(-45.0)] {
            let l = LinhaValida {
                confianca,
                angulo_graus: angulo,
                ..linha(320.0, 0)
            };
            assert!(matches!(
                avaliar_visao(&janela(l), &[320; 20], dominio(), limiar),
                StatusEnsaio::Aprovado
            ));
        }
    }
}

#[test]
fn ciclo_50_51_e_200_amostras() {
    assert!(matches!(
        avaliar_ciclos(&[Duration::from_millis(50); 200]),
        StatusEnsaio::Aprovado
    ));
    for indice in 0..200 {
        let mut duracoes = [Duration::from_millis(50); 200];
        duracoes[indice] = Duration::from_millis(51);
        assert!(matches!(avaliar_ciclos(&duracoes), StatusEnsaio::Reprovado));
    }
}

#[test]
fn ciclos_abaixo_do_teto_e_duracoes_heterogeneas_aprovam() {
    let duracoes: Vec<_> = (0..200).map(|i| Duration::from_millis(i % 51)).collect();
    assert!(matches!(avaliar_ciclos(&duracoes), StatusEnsaio::Aprovado));
    assert!(matches!(
        avaliar_ciclos(&[Duration::ZERO; 200]),
        StatusEnsaio::Aprovado
    ));
    assert!(matches!(
        avaliar_ciclos(&[Duration::from_nanos(49_999_999); 200]),
        StatusEnsaio::Aprovado
    ));
}

#[test]
fn um_nanosegundo_acima_do_teto_reprova_sem_arredondar_ou_usar_media() {
    let mut duracoes = [Duration::ZERO; 200];
    duracoes[199] = Duration::from_nanos(50_000_001);
    assert!(matches!(avaliar_ciclos(&duracoes), StatusEnsaio::Reprovado));
    duracoes[199] = Duration::MAX;
    assert!(matches!(avaliar_ciclos(&duracoes), StatusEnsaio::Reprovado));
}

#[test]
fn ciclos_com_quantidade_diferente_de_200_sao_invalidos_nao_reprovados() {
    for quantidade in [0, 1, 199, 201, 400] {
        assert!(matches!(
            avaliar_ciclos(&vec![Duration::from_millis(50); quantidade]),
            StatusEnsaio::Invalido
        ));
    }
}
