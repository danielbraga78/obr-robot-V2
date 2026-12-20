use obr_robot::vision::preparacao::{
    ConfigPreparacao, Ponto, PontoReal, Roi, RoiValidada, preparar,
};
use obr_robot::vision::quadro::{
    Envelope, EpocaFonte, ErroPreparacao, Formato, Orientacao, QuadroEntrada, QuadroValidado,
};

fn entrada<'a>(
    formato: Formato,
    largura: u32,
    altura: u32,
    stride: u32,
    canais: u8,
    dados: &'a [u8],
) -> QuadroEntrada<'a> {
    QuadroEntrada {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(41),
            timestamp_captura_us: 1_000_000,
        },
        formato,
        largura,
        altura,
        stride,
        canais,
        orientacao: Orientacao::Normal,
        dados,
    }
}

#[test]
fn layout_exato_e_padding() {
    let dados = [1, 2, 3, 4, 165, 165, 5, 6, 7, 8, 165, 165];
    let quadro = QuadroValidado::validar(entrada(Formato::Gray8, 4, 2, 6, 1, &dados)).unwrap();

    assert_eq!(quadro.pixel_buffer(3, 1), Ok(8));
    assert_eq!(
        quadro.pixel_buffer(4, 1),
        Err(ErroPreparacao::CoordenadaForaDoDominio)
    );
    assert_eq!(
        quadro.pixel_buffer(0, 2),
        Err(ErroPreparacao::CoordenadaForaDoDominio)
    );

    let dados_excedentes = [1, 2, 3, 4, 165, 165, 5, 6, 7, 8, 165, 165, 99];
    for (dados, recebido) in [(&dados[..11], 11), (&dados_excedentes[..], 13)] {
        assert!(matches!(
            QuadroValidado::validar(entrada(
                Formato::Gray8,
                4,
                2,
                6,
                1,
                dados,
            )),
            Err(ErroPreparacao::ComprimentoInvalido {
                esperado: 12,
                recebido: valor,
            }) if valor == recebido
        ));
    }

    let sem_padding = [9, 8, 7, 6, 5, 4, 3, 2];
    assert!(QuadroValidado::validar(entrada(Formato::Gray8, 4, 2, 4, 1, &sem_padding,)).is_ok());
}

#[test]
fn layout_rejeita_metadados() {
    let dados = [0; 8];

    for formato in [Formato::Rgb24, Formato::Yuv420] {
        assert!(matches!(
            QuadroValidado::validar(entrada(formato, 4, 2, 4, 1, &dados)),
            Err(ErroPreparacao::FormatoNaoSuportado)
        ));
    }

    for canais in [0, 3] {
        assert!(matches!(
            QuadroValidado::validar(entrada(Formato::Gray8, 4, 2, 4, canais, &dados,)),
            Err(ErroPreparacao::CanaisInvalidos)
        ));
    }

    for (largura, altura) in [(0, 2), (4, 0)] {
        assert!(matches!(
            QuadroValidado::validar(entrada(Formato::Gray8, largura, altura, 4, 1, &dados,)),
            Err(ErroPreparacao::DimensoesInvalidas)
        ));
    }

    assert!(matches!(
        QuadroValidado::validar(entrada(Formato::Gray8, 4, 2, 3, 1, &dados[..6],)),
        Err(ErroPreparacao::StrideInvalido)
    ));
}

#[test]
fn comprimento_maximo_sem_alocacao() {
    let resultado = QuadroValidado::validar(entrada(
        Formato::Gray8,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        1,
        &[],
    ));

    match usize::try_from(u32::MAX)
        .ok()
        .and_then(|dimensao| dimensao.checked_mul(dimensao))
    {
        Some(esperado) => assert!(matches!(
            resultado,
            Err(ErroPreparacao::ComprimentoInvalido {
                esperado: real,
                recebido: 0,
            }) if real == esperado
        )),
        None => assert!(matches!(resultado, Err(ErroPreparacao::AritmeticaInvalida))),
    }
}

fn config_roi(roi: Roi, y_ref: u32) -> ConfigPreparacao {
    ConfigPreparacao {
        roi: Some(roi),
        y_ref: Some(y_ref),
    }
}

#[test]
fn roi_referencias_e_conversoes() {
    let r = RoiValidada::validar(
        config_roi(
            Roi {
                x0: 100,
                y0: 200,
                largura: 440,
                altura: 280,
            },
            400,
        ),
        640,
        480,
    )
    .unwrap();

    assert_eq!(
        r.roi(),
        Roi {
            x0: 100,
            y0: 200,
            largura: 440,
            altura: 280
        }
    );
    assert_eq!(r.y_ref(), 400);
    assert_eq!(r.y_local_ref(), 200);
    assert_eq!(r.x_ref(), 320);
    assert_eq!(
        r.local_para_canonico(Ponto { x: 200, y: 200 }),
        Ok(Ponto { x: 300, y: 400 }),
    );
    assert_eq!(
        r.local_para_canonico(Ponto { x: 439, y: 279 }),
        Ok(Ponto { x: 539, y: 479 }),
    );
    for p in [Ponto { x: 440, y: 0 }, Ponto { x: 0, y: 280 }] {
        assert_eq!(
            r.local_para_canonico(p),
            Err(ErroPreparacao::CoordenadaForaDoDominio),
        );
    }

    let impar = RoiValidada::validar(
        config_roi(
            Roi {
                x0: 0,
                y0: 0,
                largura: 639,
                altura: 480,
            },
            0,
        ),
        639,
        480,
    )
    .unwrap();
    assert_eq!(impar.x_ref(), 319);
}

#[test]
fn roi_configuracao_invalida() {
    assert_eq!(
        RoiValidada::validar(
            ConfigPreparacao {
                roi: None,
                y_ref: Some(0),
            },
            640,
            480,
        ),
        Err(ErroPreparacao::RoiAusente),
    );

    let roi = Roi {
        x0: 100,
        y0: 200,
        largura: 440,
        altura: 280,
    };
    assert_eq!(
        RoiValidada::validar(
            ConfigPreparacao {
                roi: Some(roi),
                y_ref: None,
            },
            640,
            480,
        ),
        Err(ErroPreparacao::ReferenciaAusente),
    );

    for invalida in [
        Roi { largura: 0, ..roi },
        Roi { altura: 0, ..roi },
        Roi {
            x0: 630,
            largura: 20,
            ..roi
        },
        Roi {
            y0: 470,
            altura: 20,
            ..roi
        },
    ] {
        assert_eq!(
            RoiValidada::validar(config_roi(invalida, 200), 640, 480),
            Err(ErroPreparacao::RoiInvalida),
        );
    }

    for y_ref in [199, 480] {
        assert_eq!(
            RoiValidada::validar(config_roi(roi, y_ref), 640, 480),
            Err(ErroPreparacao::ReferenciaInvalida),
        );
    }
    for y_ref in [200, 479] {
        assert!(RoiValidada::validar(config_roi(roi, y_ref), 640, 480).is_ok());
    }

    assert_eq!(
        RoiValidada::validar(
            config_roi(
                Roi {
                    x0: u32::MAX,
                    y0: 0,
                    largura: 1,
                    altura: 1,
                },
                0,
            ),
            u32::MAX,
            1,
        ),
        Err(ErroPreparacao::AritmeticaInvalida),
    );
    assert_eq!(
        RoiValidada::validar(
            config_roi(
                Roi {
                    x0: 0,
                    y0: u32::MAX,
                    largura: 1,
                    altura: 1,
                },
                u32::MAX,
            ),
            1,
            u32::MAX,
        ),
        Err(ErroPreparacao::AritmeticaInvalida),
    );

    for (largura, altura) in [(0, 1), (1, 0)] {
        assert_eq!(
            RoiValidada::validar(config_roi(roi, 200), largura, altura),
            Err(ErroPreparacao::DimensoesInvalidas),
        );
    }
}

#[test]
fn roi_centros_reais() {
    let r = RoiValidada::validar(
        config_roi(
            Roi {
                x0: 100,
                y0: 200,
                largura: 440,
                altura: 280,
            },
            400,
        ),
        640,
        480,
    )
    .unwrap();

    assert_eq!(
        r.local_real_para_canonico(PontoReal { x: 200.5, y: 200.0 }),
        Ok(PontoReal { x: 300.5, y: 400.0 }),
    );
    assert_eq!(
        r.local_real_para_canonico(PontoReal { x: 439.0, y: 279.0 }),
        Ok(PontoReal { x: 539.0, y: 479.0 }),
    );
    for p in [
        PontoReal { x: -0.25, y: 0.0 },
        PontoReal { x: 439.25, y: 0.0 },
        PontoReal { x: 0.0, y: 279.25 },
    ] {
        assert_eq!(
            r.local_real_para_canonico(p),
            Err(ErroPreparacao::CoordenadaForaDoDominio),
        );
    }
    for p in [
        PontoReal {
            x: f64::NAN,
            y: 0.0,
        },
        PontoReal {
            x: f64::INFINITY,
            y: 0.0,
        },
        PontoReal {
            x: f64::NEG_INFINITY,
            y: 0.0,
        },
        PontoReal {
            x: 0.0,
            y: f64::NAN,
        },
        PontoReal {
            x: 0.0,
            y: f64::INFINITY,
        },
        PontoReal {
            x: 0.0,
            y: f64::NEG_INFINITY,
        },
    ] {
        assert_eq!(
            r.local_real_para_canonico(p),
            Err(ErroPreparacao::NaoFinito),
        );
    }

    let unidade = RoiValidada::validar(
        config_roi(
            Roi {
                x0: 0,
                y0: 0,
                largura: 1,
                altura: 1,
            },
            0,
        ),
        1,
        1,
    )
    .unwrap();
    assert_eq!(
        unidade.local_real_para_canonico(PontoReal { x: 0.0, y: 0.0 }),
        Ok(PontoReal { x: 0.0, y: 0.0 }),
    );
    for p in [
        PontoReal { x: 0.000_1, y: 0.0 },
        PontoReal {
            x: 0.0,
            y: -0.000_1,
        },
    ] {
        assert_eq!(
            unidade.local_real_para_canonico(p),
            Err(ErroPreparacao::CoordenadaForaDoDominio),
        );
    }

    let limite = RoiValidada::validar(
        config_roi(
            Roi {
                x0: u32::MAX - 1,
                y0: 0,
                largura: 1,
                altura: 1,
            },
            0,
        ),
        u32::MAX,
        1,
    )
    .unwrap();
    assert_eq!(
        limite.local_real_para_canonico(PontoReal { x: 0.0, y: 0.0 }),
        Ok(PontoReal {
            x: f64::from(u32::MAX - 1),
            y: 0.0,
        }),
    );
}

fn entrada_orientada<'a>(
    largura: u32,
    altura: u32,
    stride: u32,
    orientacao: Orientacao,
    dados: &'a [u8],
) -> QuadroEntrada<'a> {
    QuadroEntrada {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(41),
            timestamp_captura_us: 1_000_000,
        },
        formato: Formato::Gray8,
        largura,
        altura,
        stride,
        canais: 1,
        orientacao,
        dados,
    }
}

fn roi_padrao() -> ConfigPreparacao {
    config_roi(
        Roi {
            x0: 1,
            y0: 0,
            largura: 2,
            altura: 2,
        },
        1,
    )
}

#[test]
fn orientacao_antes_da_roi() {
    let dados = [
        1, 2, 3, 4, 165, 165, 5, 6, 7, 8, 165, 165, 9, 10, 11, 12, 165, 165,
    ];
    let locais = [
        Ponto { x: 0, y: 0 },
        Ponto { x: 1, y: 0 },
        Ponto { x: 0, y: 1 },
        Ponto { x: 1, y: 1 },
    ];

    for (orientacao, esperado) in [
        (Orientacao::Normal, [2, 3, 6, 7]),
        (Orientacao::Rot180, [11, 10, 7, 6]),
        (Orientacao::FlipH, [3, 2, 7, 6]),
        (Orientacao::FlipV, [10, 11, 6, 7]),
    ] {
        let imagem =
            preparar(entrada_orientada(4, 3, 6, orientacao, &dados), roi_padrao()).unwrap();
        let obtido: Vec<_> = locais
            .iter()
            .map(|&p| imagem.pixel_local(p).unwrap())
            .collect();
        assert_eq!(obtido, esperado, "orientação {orientacao:?}");
    }
}

#[test]
fn orientacao_impar() {
    let mut dados = vec![0; 479 * 641];
    dados[200 * 641 + 150] = 73;
    let config = config_roi(
        Roi {
            x0: 100,
            y0: 100,
            largura: 400,
            altura: 300,
        },
        200,
    );

    let imagem = preparar(
        entrada_orientada(639, 479, 641, Orientacao::FlipH, &dados),
        config,
    )
    .unwrap();
    let local = Ponto { x: 388, y: 100 };
    assert_eq!(imagem.pixel_local(local), Ok(73));
    assert_eq!(
        imagem.roi_validada().local_para_canonico(local),
        Ok(Ponto { x: 488, y: 200 }),
    );
}

#[test]
fn orientacao_unitaria() {
    for orientacao in [
        Orientacao::Normal,
        Orientacao::Rot180,
        Orientacao::FlipH,
        Orientacao::FlipV,
    ] {
        let imagem = preparar(
            entrada_orientada(1, 1, 2, orientacao, &[73, 165]),
            config_roi(
                Roi {
                    x0: 0,
                    y0: 0,
                    largura: 1,
                    altura: 1,
                },
                0,
            ),
        )
        .unwrap();
        assert_eq!(imagem.pixel_local(Ponto { x: 0, y: 0 }), Ok(73));
    }
}

#[test]
fn envelope_preservado() {
    let dados = [
        1, 2, 3, 4, 165, 165, 5, 6, 7, 8, 165, 165, 9, 10, 11, 12, 165, 165,
    ];
    for epoca in [41, u64::MAX] {
        for timestamp in [0, 1_000_000, u64::MAX] {
            for orientacao in [
                Orientacao::Normal,
                Orientacao::Rot180,
                Orientacao::FlipH,
                Orientacao::FlipV,
            ] {
                let mut entrada = entrada_orientada(4, 3, 6, orientacao, &dados);
                entrada.envelope = Envelope {
                    epoca_fonte: EpocaFonte(epoca),
                    timestamp_captura_us: timestamp,
                };
                let imagem = preparar(entrada, roi_padrao()).unwrap();
                assert_eq!(
                    imagem.envelope(),
                    Envelope {
                        epoca_fonte: EpocaFonte(epoca),
                        timestamp_captura_us: timestamp,
                    },
                );
                assert_eq!(imagem.largura_quadro(), 4);
                assert_eq!(imagem.altura_quadro(), 3);
                assert_eq!(imagem.roi_validada().x_ref(), 2);
                assert_eq!(
                    imagem.pixel_local(Ponto { x: 2, y: 0 }),
                    Err(ErroPreparacao::CoordenadaForaDoDominio),
                );
            }
        }
    }
}

#[test]
fn preparar_valida_quadro_antes_da_roi() {
    assert!(matches!(
        preparar(
            entrada(Formato::Gray8, 0, 1, 0, 1, &[]),
            ConfigPreparacao {
                roi: None,
                y_ref: None,
            },
        ),
        Err(ErroPreparacao::DimensoesInvalidas),
    ));
    let quadro_valido = [1];
    assert!(matches!(
        preparar(
            entrada(Formato::Gray8, 1, 1, 1, 1, &quadro_valido),
            ConfigPreparacao {
                roi: None,
                y_ref: None,
            },
        ),
        Err(ErroPreparacao::RoiAusente),
    ));
}

#[test]
fn acessores_publicos_quadro_validado() {
    let dados = [1, 2, 3, 4, 165, 165, 5, 6, 7, 8, 165, 165];
    let envelope = Envelope {
        epoca_fonte: EpocaFonte(u64::MAX),
        timestamp_captura_us: 0,
    };
    let mut entrada = entrada_orientada(4, 2, 6, Orientacao::FlipV, &dados);
    entrada.envelope = envelope;

    let quadro = QuadroValidado::validar(entrada).unwrap();
    assert_eq!(quadro.envelope(), envelope);
    assert_eq!(quadro.largura(), 4);
    assert_eq!(quadro.altura(), 2);
    assert_eq!(quadro.orientacao(), Orientacao::FlipV);
}

#[test]
fn roi_precede_referencia_ausente() {
    assert_eq!(
        RoiValidada::validar(
            ConfigPreparacao {
                roi: Some(Roi {
                    x0: u32::MAX,
                    y0: 0,
                    largura: 1,
                    altura: 1,
                }),
                y_ref: None,
            },
            u32::MAX,
            1,
        ),
        Err(ErroPreparacao::AritmeticaInvalida),
    );
    assert_eq!(
        RoiValidada::validar(
            ConfigPreparacao {
                roi: Some(Roi {
                    x0: 4,
                    y0: 0,
                    largura: 1,
                    altura: 1,
                }),
                y_ref: None,
            },
            4,
            1,
        ),
        Err(ErroPreparacao::RoiInvalida),
    );
}
