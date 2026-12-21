#[path = "fixtures/vision_2b.rs"]
mod fixture;

use fixture::{
    Caso, Luz, Orientacao as FixtureOrientacao, catalogo, gerar, gerar_sem_linha, reorientar,
};
use obr_robot::vision::preparacao::{ConfigPreparacao, Ponto, Roi as RoiPreparacao, preparar};
use obr_robot::vision::quadro::{
    Envelope, EpocaFonte, ErroPreparacao, Formato, Orientacao as VisOrientacao, QuadroEntrada,
};

const LARGURA_QUADRO: u32 = 640;
const ALTURA_QUADRO: u32 = 480;
const STRIDE_QUADRO: usize = 648;
const ROI_X0: u32 = 100;
const ROI_Y0: u32 = 200;
const ROI_LARGURA: u32 = 440;
const ROI_ALTURA: u32 = 280;
const INDICES_REGRESSAO: [u32; 3] = [0, 2, 19];
const ORIENTACOES: [VisOrientacao; 4] = [
    VisOrientacao::Normal,
    VisOrientacao::Rot180,
    VisOrientacao::FlipH,
    VisOrientacao::FlipV,
];

fn entrada(q: &fixture::Quadro) -> QuadroEntrada<'_> {
    QuadroEntrada {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(q.envelope.epoca_fonte),
            timestamp_captura_us: q.envelope.timestamp_captura_us,
        },
        // A API produtiva aceita unicamente Gray8; mapeamento exaustivo fiel aos
        // tipos realmente existentes, sem conversão de formatos inválidos.
        formato: Formato::Gray8,
        largura: q.largura,
        altura: q.altura,
        stride: q.stride,
        canais: q.canais,
        orientacao: mapear_orientacao(q.orientacao),
        dados: &q.dados,
    }
}

fn mapear_orientacao(orientacao: FixtureOrientacao) -> VisOrientacao {
    match orientacao {
        FixtureOrientacao::Normal => VisOrientacao::Normal,
        FixtureOrientacao::Rot180 => VisOrientacao::Rot180,
        FixtureOrientacao::FlipH => VisOrientacao::FlipH,
        FixtureOrientacao::FlipV => VisOrientacao::FlipV,
    }
}

fn desmapear_orientacao(orientacao: VisOrientacao) -> FixtureOrientacao {
    match orientacao {
        VisOrientacao::Normal => FixtureOrientacao::Normal,
        VisOrientacao::Rot180 => FixtureOrientacao::Rot180,
        VisOrientacao::FlipH => FixtureOrientacao::FlipH,
        VisOrientacao::FlipV => FixtureOrientacao::FlipV,
    }
}

fn config(perfil: &fixture::Perfil) -> ConfigPreparacao {
    ConfigPreparacao {
        roi: Some(RoiPreparacao {
            x0: perfil.roi.x0,
            y0: perfil.roi.y0,
            largura: perfil.roi.largura,
            altura: perfil.roi.altura,
        }),
        y_ref: Some(perfil.y_ref),
    }
}

#[test]
fn fixtures_preservam_pixels_pela_api_3a() {
    let sequencias = catalogo();
    assert_eq!(sequencias.len(), 20, "catálogo deve ter 20 sequências");

    for sequencia in sequencias {
        for indice in INDICES_REGRESSAO {
            let amostra = gerar(sequencia, indice).expect("índice deve ser válido");
            assert_eq!(amostra.quadro.orientacao, FixtureOrientacao::Normal);

            for orientacao in ORIENTACOES {
                let orientada = reorientar(&amostra, desmapear_orientacao(orientacao))
                    .expect("a fixture deve produzir cada orientação");
                assert_eq!(mapear_orientacao(orientada.quadro.orientacao), orientacao);

                // A amostra reorientada fisicamente vai para a API com sua
                // orientação correspondente; nunca a amostra Normal com metadados
                // de orientação incompatíveis.
                let preparada = preparar(entrada(&orientada.quadro), config(&orientada.perfil))
                    .unwrap_or_else(|erro| {
                        panic!(
                            "preparar falhou para {} índice {indice} {orientacao:?}: {erro:?}",
                            sequencia.id
                        )
                    });

                // Envelope preservado bit a bit via API.
                assert_eq!(
                    preparada.envelope(),
                    Envelope {
                        epoca_fonte: EpocaFonte(amostra.quadro.envelope.epoca_fonte),
                        timestamp_captura_us: amostra.quadro.envelope.timestamp_captura_us,
                    },
                    "envelope para {} índice {indice} {orientacao:?}",
                    sequencia.id
                );

                // Dimensões do quadro via API.
                assert_eq!(preparada.largura_quadro(), LARGURA_QUADRO);
                assert_eq!(preparada.altura_quadro(), ALTURA_QUADRO);

                // Perfil/ROI validado via API.
                let roi = preparada.roi_validada();
                assert_eq!(
                    roi.roi(),
                    RoiPreparacao {
                        x0: ROI_X0,
                        y0: ROI_Y0,
                        largura: ROI_LARGURA,
                        altura: ROI_ALTURA,
                    },
                    "ROI para {} índice {indice} {orientacao:?}",
                    sequencia.id
                );
                assert_eq!(roi.y_ref(), 400);
                assert_eq!(roi.y_local_ref(), 200);
                assert_eq!(roi.x_ref(), 320);

                // Oráculo independente: buffer canônico da amostra original
                // (orientação Normal) e offset literal da ROI. Não usar
                // fixture::Verdade nem qualquer conversão geométrica produtiva
                // para determinar o pixel esperado.
                for y_local in 0..ROI_ALTURA {
                    for x_local in 0..ROI_LARGURA {
                        let offset_canonico = (ROI_Y0 + y_local) as usize * STRIDE_QUADRO
                            + (ROI_X0 + x_local) as usize;
                        let esperado = amostra.quadro.dados[offset_canonico];
                        let obtido = preparada
                            .pixel_local(Ponto {
                                x: x_local,
                                y: y_local,
                            })
                            .unwrap_or_else(|erro| {
                                panic!(
                                    "pixel_local falhou para {} índice {indice} {orientacao:?} em ({x_local},{y_local}): {erro:?}",
                                    sequencia.id
                                )
                            });
                        assert_eq!(
                            obtido, esperado,
                            "pixel divergente para {} índice {indice} {orientacao:?} em ({x_local},{y_local})",
                            sequencia.id
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn fixtures_formato_nao_cinza_nao_e_convertido_para_gray8() {
    let perfil = fixture::Perfil {
        roi: fixture::Roi {
            x0: 0,
            y0: 0,
            largura: 1,
            altura: 1,
        },
        y_ref: 0,
        limiar_confianca: 0.5,
        idade_maxima_us: 1,
    };

    // Formatos inválidos são construídos diretamente na entrada da API, nunca
    // mapeados por um conversor de teste. A API produtiva só aceita Gray8.
    for formato in [Formato::Rgb24, Formato::Yuv420] {
        let entrada_invalida = QuadroEntrada {
            envelope: Envelope {
                epoca_fonte: EpocaFonte(7),
                timestamp_captura_us: 11,
            },
            formato,
            largura: 1,
            altura: 1,
            stride: 1,
            canais: 1,
            orientacao: VisOrientacao::Normal,
            dados: &[73],
        };
        assert!(matches!(
            preparar(entrada_invalida, config(&perfil)),
            Err(ErroPreparacao::FormatoNaoSuportado)
        ));
    }
}

#[test]
fn orientacao_impar_com_padding_tem_oraculo_literal() {
    const PADDING: u8 = 0xA5;
    const ROI_ESPERADA: [u8; 9] = [2, 3, 4, 7, 8, 9, 12, 13, 14];
    const BUFFERS_ORIENTADOS: [(FixtureOrientacao, [u8; 21]); 4] = [
        (
            FixtureOrientacao::Normal,
            [
                1, 2, 3, 4, 5, PADDING, PADDING, 6, 7, 8, 9, 10, PADDING, PADDING, 11, 12, 13, 14,
                15, PADDING, PADDING,
            ],
        ),
        (
            FixtureOrientacao::Rot180,
            [
                15, 14, 13, 12, 11, PADDING, PADDING, 10, 9, 8, 7, 6, PADDING, PADDING, 5, 4, 3, 2,
                1, PADDING, PADDING,
            ],
        ),
        (
            FixtureOrientacao::FlipH,
            [
                5, 4, 3, 2, 1, PADDING, PADDING, 10, 9, 8, 7, 6, PADDING, PADDING, 15, 14, 13, 12,
                11, PADDING, PADDING,
            ],
        ),
        (
            FixtureOrientacao::FlipV,
            [
                11, 12, 13, 14, 15, PADDING, PADDING, 6, 7, 8, 9, 10, PADDING, PADDING, 1, 2, 3, 4,
                5, PADDING, PADDING,
            ],
        ),
    ];

    let perfil = fixture::Perfil {
        roi: fixture::Roi {
            x0: 1,
            y0: 0,
            largura: 3,
            altura: 3,
        },
        y_ref: 1,
        limiar_confianca: 0.5,
        idade_maxima_us: 1,
    };

    for (orientacao, dados) in BUFFERS_ORIENTADOS {
        let quadro = fixture::Quadro {
            envelope: fixture::Envelope {
                epoca_fonte: 41,
                timestamp_captura_us: 900_000,
            },
            formato: fixture::Formato::Gray8,
            largura: 5,
            altura: 3,
            stride: 7,
            canais: 1,
            orientacao,
            dados: dados.to_vec(),
        };
        let preparada = preparar(entrada(&quadro), config(&perfil)).unwrap();
        let mut indice_esperado = 0;
        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(
                    preparada.pixel_local(Ponto { x, y }),
                    Ok(ROI_ESPERADA[indice_esperado]),
                    "{orientacao:?} em ({x},{y})"
                );
                indice_esperado += 1;
            }
        }
        assert_eq!(preparada.largura_quadro(), 5);
        assert_eq!(preparada.altura_quadro(), 3);
        assert_eq!(preparada.roi_validada().x_ref(), 2);
        assert_eq!(preparada.roi_validada().y_local_ref(), 1);
    }
}

#[test]
fn fixtures_valores_sem_normalizacao_via_api_3a() {
    let sequencias = catalogo();
    let casos = [
        (Luz::Normal, 20),
        (Luz::Sombra, 15),
        (Luz::BaixoContraste, 100),
    ];

    for (luz, esperado) in casos {
        let sequencia = sequencias
            .iter()
            .find(|sequencia| sequencia.caso == Caso::C1 && sequencia.luz == luz)
            .expect("sequência C1 para a condição de luz deve existir");
        let amostra = gerar(sequencia, 0).expect("índice 0 deve ser válido");
        let preparada = preparar(entrada(&amostra.quadro), config(&amostra.perfil))
            .expect("a amostra cinza deve ser preparada pela API");
        assert_eq!(
            preparada.pixel_local(Ponto { x: 220, y: 200 }),
            Ok(esperado),
            "C1 {luz:?} deve preservar o valor fotométrico"
        );
    }

    let sem_linha = gerar_sem_linha().expect("gerar_sem_linha deve ser válido");
    let preparada = preparar(entrada(&sem_linha.quadro), config(&sem_linha.perfil))
        .expect("a fixture sem linha deve ser preparada pela API");
    assert_eq!(
        preparada.pixel_local(Ponto { x: 220, y: 200 }),
        Ok(220),
        "o fundo sem linha deve permanecer sem normalização"
    );
}
