//! T5: contrato de `observar` do plano desktop de 2026-12-19, §3 e T5.
//!
//! Proposta mínima de mapeamento, ainda sujeita a revisão: erros de preparação
//! viram `Invalida(Preparacao(erro))`; motivos de segmentação e payloads de
//! geometria são preservados, sem substituí-los por ausência ou ambiguidade.
//! O plano exige Invalida nos erros, mas não explicita todo esse mapeamento.
//!
//! Fixtures sintéticas pequenas para testar composição, não a matriz de PNGs
//! nem a correção da regressão de baixo contraste. Parâmetros fixados antes da
//! execução; nenhuma política/limiar de produção ou teste existente é alterado.
//! Não implementa replay, controle, normalização temporal ou hardware.

use obr_robot::vision::geometria::ConfigGeometria;
use obr_robot::vision::observacao::{LinhaValida, MotivoInvalida, Observacao, Payload};
use obr_robot::vision::pipeline::observar;
use obr_robot::vision::preparacao::{ConfigPreparacao, Roi};
use obr_robot::vision::quadro::{
    Envelope, EpocaFonte, ErroPreparacao, Formato, Orientacao, QuadroEntrada,
};
use obr_robot::vision::segmentacao::{ConfigSegmentacao, ModoSegmentacao};

const ENVELOPE: Envelope = Envelope {
    epoca_fonte: EpocaFonte(37),
    timestamp_captura_us: 10_050_000,
};
const ROI: Roi = Roi {
    x0: 2,
    y0: 2,
    largura: 12,
    altura: 8,
};

fn preparacao() -> ConfigPreparacao {
    ConfigPreparacao {
        roi: Some(ROI),
        y_ref: Some(6),
    }
}

fn segmentacao() -> ConfigSegmentacao {
    ConfigSegmentacao {
        modo: ModoSegmentacao::Global { limiar: 120 },
        fundo_min_ausencia: 80,
    }
}

fn geometria() -> ConfigGeometria {
    ConfigGeometria {
        largura_min: 3,
        largura_max: 3,
        y_inicio: 2,
        y_fim: 10,
        suporte_min: 3,
        deslocamento_max: 1,
        limiar_confianca: 0.5,
    }
}

// Quadro 16×12, stride 20. Padding preto é deliberadamente adversarial:
// se for confundido com pixels da ROI, não deve passar despercebido.
fn raster(inicios_de_trilha: &[usize]) -> Vec<u8> {
    let mut dados = vec![0; 20 * 12];
    for y in 0..12 {
        dados[y * 20..y * 20 + 16].fill(220);
    }
    for y in 2..10 {
        for &x in inicios_de_trilha {
            dados[y * 20 + x..y * 20 + x + 3].fill(100);
        }
    }
    dados
}

fn entrada(dados: &[u8]) -> QuadroEntrada<'_> {
    QuadroEntrada {
        envelope: ENVELOPE,
        formato: Formato::Gray8,
        largura: 16,
        altura: 12,
        stride: 20,
        canais: 1,
        orientacao: Orientacao::Normal,
        dados,
    }
}

fn valida_esperada() -> Payload {
    // Faixa x=9,10,11: centro global 10; referência 16/2=8; erro +2.
    // Oito linhas de suporte em oito, verticais, incluindo y_ref=6.
    Payload::Valida(LinhaValida {
        x_centroide: 10.0,
        y_ref: 6,
        erro_lateral: 2,
        confianca: 1.0,
        angulo_graus: Some(0.0),
    })
}

fn exigir(observacao: Observacao, envelope: Envelope, payload: Payload) {
    assert_eq!(observacao.envelope, envelope, "envelope original perdido");
    assert_eq!(
        observacao.payload, payload,
        "payload divergente do contrato"
    );
}

#[test]
fn envelope_preservado_nos_quatro_payloads() {
    // Detecta implementação constante (sempre Ambigua/Ausente), geometria local
    // confundida com global e perda de envelope em qualquer caminho de saída.
    for (dados, esperado) in [
        (raster(&[9]), valida_esperada()),
        (raster(&[]), Payload::Ausente),
        (raster(&[3, 9]), Payload::Ambigua),
        (
            vec![220; 239],
            Payload::Invalida {
                motivo: MotivoInvalida::Preparacao(ErroPreparacao::ComprimentoInvalido {
                    esperado: 240,
                    recebido: 239,
                }),
            },
        ),
    ] {
        exigir(
            observar(entrada(&dados), preparacao(), &segmentacao(), &geometria()),
            ENVELOPE,
            esperado,
        );
    }
}

#[test]
fn orientacao_e_roi_sao_aplicadas_antes_da_geometria() {
    // FlipH leva centro 10 para 15-10=5, ainda na ROI; erro 5-8=-3.
    // Detecta pipeline que ignora a preparação ou usa centroide local.
    let dados = raster(&[9]);
    let mut quadro = entrada(&dados);
    quadro.orientacao = Orientacao::FlipH;
    exigir(
        observar(quadro, preparacao(), &segmentacao(), &geometria()),
        ENVELOPE,
        Payload::Valida(LinhaValida {
            x_centroide: 5.0,
            y_ref: 6,
            erro_lateral: -3,
            confianca: 1.0,
            angulo_graus: Some(0.0),
        }),
    );
}

#[test]
fn fliph_orienta_o_quadro_antes_de_recortar_roi_assimetrica() {
    let config = ConfigPreparacao {
        roi: Some(Roi {
            x0: 1,
            largura: 10,
            ..ROI
        }),
        ..preparacao()
    };
    // ROI canônica [1,11), assimétrica no quadro de largura 16.
    // Faixa original x=8,9,10: centro 9. FlipH global leva a x=5,6,7,
    // centro 15-9=6, erro 6-8=-2. Recortar primeiro e espelhar a ROI
    // produziria x=1,2,3, centro 1+(10-1)-(9-1)=2, erro -6.
    // A faixa tem largura 3 e suporte 8/8 em ambos os casos: não depende
    // de rejeitar uma faixa truncada para distinguir as duas ordens.
    let dados = raster(&[8]);
    for (orientacao, centro, erro) in [(Orientacao::Normal, 9.0, 1), (Orientacao::FlipH, 6.0, -2)] {
        let mut quadro = entrada(&dados);
        quadro.orientacao = orientacao;
        exigir(
            observar(quadro, config, &segmentacao(), &geometria()),
            ENVELOPE,
            Payload::Valida(LinhaValida {
                x_centroide: centro,
                y_ref: 6,
                erro_lateral: erro,
                confianca: 1.0,
                angulo_graus: Some(0.0),
            }),
        );
    }
}

#[test]
fn envelope_nao_e_recriado_nem_normalizado_por_entrega() {
    // O pipeline não é adaptador de replay. Valores extremos são metadados,
    // não motivo para fabricar época/carimbo ou usar tempo de processamento.
    let dados = raster(&[9]);
    for envelope in [
        ENVELOPE,
        Envelope {
            epoca_fonte: EpocaFonte(u64::MAX),
            timestamp_captura_us: 0,
        },
        Envelope {
            epoca_fonte: EpocaFonte(0),
            timestamp_captura_us: u64::MAX,
        },
    ] {
        let mut quadro = entrada(&dados);
        quadro.envelope = envelope;
        exigir(
            observar(quadro, preparacao(), &segmentacao(), &geometria()),
            envelope,
            valida_esperada(),
        );
    }
}

#[test]
fn layout_invalido_nao_e_extraido_parcialmente_nem_vira_ausente() {
    // Truncamento/excesso mantêm toda a ROI legível: aceitar só a parte útil
    // seria bug, pois o contrato de preparação exige comprimento exato.
    let dados = raster(&[9]);
    let mut excesso = dados.clone();
    excesso.push(220);
    let base = entrada(&dados);
    for (quadro, erro) in [
        (
            QuadroEntrada {
                formato: Formato::Rgb24,
                ..base
            },
            ErroPreparacao::FormatoNaoSuportado,
        ),
        (
            QuadroEntrada {
                formato: Formato::Yuv420,
                ..base
            },
            ErroPreparacao::FormatoNaoSuportado,
        ),
        (
            QuadroEntrada { canais: 3, ..base },
            ErroPreparacao::CanaisInvalidos,
        ),
        (
            QuadroEntrada { largura: 0, ..base },
            ErroPreparacao::DimensoesInvalidas,
        ),
        (
            QuadroEntrada { stride: 15, ..base },
            ErroPreparacao::StrideInvalido,
        ),
        (
            QuadroEntrada {
                dados: &dados[..239],
                ..base
            },
            ErroPreparacao::ComprimentoInvalido {
                esperado: 240,
                recebido: 239,
            },
        ),
        (
            QuadroEntrada {
                dados: &excesso,
                ..base
            },
            ErroPreparacao::ComprimentoInvalido {
                esperado: 240,
                recebido: 241,
            },
        ),
    ] {
        exigir(
            observar(quadro, preparacao(), &segmentacao(), &geometria()),
            ENVELOPE,
            Payload::Invalida {
                motivo: MotivoInvalida::Preparacao(erro),
            },
        );
    }
}

#[test]
fn roi_e_referencia_invalidas_preservam_motivo_de_preparacao() {
    let dados = raster(&[9]);
    for (config, erro) in [
        (
            ConfigPreparacao {
                roi: None,
                ..preparacao()
            },
            ErroPreparacao::RoiAusente,
        ),
        (
            ConfigPreparacao {
                roi: Some(Roi { largura: 0, ..ROI }),
                ..preparacao()
            },
            ErroPreparacao::RoiInvalida,
        ),
        (
            ConfigPreparacao {
                roi: Some(Roi { x0: 15, ..ROI }),
                ..preparacao()
            },
            ErroPreparacao::RoiInvalida,
        ),
        (
            ConfigPreparacao {
                y_ref: None,
                ..preparacao()
            },
            ErroPreparacao::ReferenciaAusente,
        ),
        (
            ConfigPreparacao {
                y_ref: Some(10),
                ..preparacao()
            },
            ErroPreparacao::ReferenciaInvalida,
        ),
    ] {
        exigir(
            observar(entrada(&dados), config, &segmentacao(), &geometria()),
            ENVELOPE,
            Payload::Invalida {
                motivo: MotivoInvalida::Preparacao(erro),
            },
        );
    }
}

#[test]
fn erro_de_segmentacao_nao_e_ocultado_como_ausencia() {
    let dados = raster(&[]);
    let config = ConfigSegmentacao {
        modo: ModoSegmentacao::Local {
            raio: 0,
            vizinhanca: 1,
            contraste_min: 20.0,
        },
        ..segmentacao()
    };
    exigir(
        observar(entrada(&dados), preparacao(), &config, &geometria()),
        ENVELOPE,
        Payload::Invalida {
            motivo: MotivoInvalida::Configuracao,
        },
    );
}

#[test]
fn erro_de_geometria_nao_e_ocultado_como_ausencia() {
    let dados = raster(&[]);
    for config in [
        ConfigGeometria {
            largura_min: 0,
            ..geometria()
        },
        ConfigGeometria {
            limiar_confianca: f64::NAN,
            ..geometria()
        },
    ] {
        exigir(
            observar(entrada(&dados), preparacao(), &segmentacao(), &config),
            ENVELOPE,
            Payload::Invalida {
                motivo: MotivoInvalida::Configuracao,
            },
        );
    }
}

#[test]
fn falhas_simultaneas_preservam_preparacao_e_erros_de_configuracao() {
    let dados = raster(&[9]);
    let segmento_invalido = ConfigSegmentacao {
        modo: ModoSegmentacao::Local {
            raio: 0,
            vizinhanca: 1,
            contraste_min: 20.0,
        },
        ..segmentacao()
    };
    let geometria_invalida = ConfigGeometria {
        largura_min: 0,
        ..geometria()
    };
    // Controles com o mesmo raster: cada configuração defeituosa é rejeitada
    // isoladamente; com ambas válidas, a linha não é inválida nem ausente.
    // raio=0 e largura_min=0 retornam ambos Configuracao no contrato real.
    // Portanto o caso duplamente inválido protege o resultado da composição,
    // mas sozinho NÃO distingue qual dessas duas validações ocorreu primeiro.
    for (segmento, geometria, esperado) in [
        (segmentacao(), geometria(), valida_esperada()),
        (
            segmento_invalido,
            geometria(),
            Payload::Invalida {
                motivo: MotivoInvalida::Configuracao,
            },
        ),
        (
            segmentacao(),
            geometria_invalida,
            Payload::Invalida {
                motivo: MotivoInvalida::Configuracao,
            },
        ),
        (
            segmento_invalido,
            geometria_invalida,
            Payload::Invalida {
                motivo: MotivoInvalida::Configuracao,
            },
        ),
    ] {
        exigir(
            observar(entrada(&dados), preparacao(), &segmento, &geometria),
            ENVELOPE,
            esperado,
        );
        // O quadro truncado continua com toda a ROI legível. Mesmo assim,
        // seu erro de preparação prevalece sobre uma ou ambas as configs
        // inválidas: validar etapas posteriores antes dele mudaria o motivo.
        exigir(
            observar(entrada(&dados[..239]), preparacao(), &segmento, &geometria),
            ENVELOPE,
            Payload::Invalida {
                motivo: MotivoInvalida::Preparacao(ErroPreparacao::ComprimentoInvalido {
                    esperado: 240,
                    recebido: 239,
                }),
            },
        );
    }
}

#[test]
fn evidencia_residual_nao_e_apagada_para_validar_linha() {
    // Mesma faixa geométrica perfeita, mas evidência residual explicitamente
    // ativada pelo contrato fotométrico: o pipeline deve preservar o veto.
    let dados = raster(&[9]);
    let config = ConfigSegmentacao {
        fundo_min_ausencia: 140,
        ..segmentacao()
    };
    exigir(
        observar(entrada(&dados), preparacao(), &config, &geometria()),
        ENVELOPE,
        Payload::Ambigua,
    );
}
