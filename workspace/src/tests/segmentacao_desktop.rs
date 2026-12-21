use obr_robot::vision::observacao::MotivoInvalida;
use obr_robot::vision::preparacao::{ConfigPreparacao, Roi, preparar};
use obr_robot::vision::quadro::{Envelope, EpocaFonte, Formato, Orientacao, QuadroEntrada};
use obr_robot::vision::segmentacao::{ConfigSegmentacao, Mascara, ModoSegmentacao, segmentar};

#[path = "support/cenarios.rs"]
mod cenarios;

fn entrada<'a>(
    dados: &'a [u8],
    largura: u32,
    altura: u32,
    stride: u32,
    orientacao: Orientacao,
) -> QuadroEntrada<'a> {
    QuadroEntrada {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(1),
            timestamp_captura_us: 1_000,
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

fn imagem<'a>(
    dados: &'a [u8],
    largura: u32,
    altura: u32,
    stride: u32,
    orientacao: Orientacao,
    roi: Roi,
) -> obr_robot::vision::preparacao::ImagemPreparada<'a> {
    preparar(
        entrada(dados, largura, altura, stride, orientacao),
        ConfigPreparacao {
            roi: Some(roi),
            y_ref: Some(roi.y0 + roi.altura / 2),
        },
    )
    .expect("a imagem GRAY8 e a ROI de fixture devem ser válidas")
}

fn config_local(raio: u32, vizinhanca: u32, contraste_min: f64) -> ConfigSegmentacao {
    ConfigSegmentacao {
        modo: ModoSegmentacao::Local {
            raio,
            vizinhanca,
            contraste_min,
        },
        fundo_min_ausencia: 140,
    }
}

fn quadro_faixa(inicio: u32, fim: u32, largura: u32) -> Vec<u8> {
    let mut dados = vec![105; usize::try_from(largura).expect("largura cabe em usize")];
    for x in inicio..fim {
        dados[usize::try_from(x).expect("x cabe em usize")] = 75;
    }
    dados
}

fn assert_mascara(mascara: Result<Mascara, MotivoInvalida>, esperado: &[bool], residencia: bool) {
    let mascara = mascara.expect("configuração de segmentação deve ser válida");
    assert_eq!(mascara.pixels, esperado);
    assert_eq!(mascara.evidencia_residual, residencia);
}

#[test]
fn global_120_nao_separa_75_105() {
    let cenario = cenarios::baixo_contraste_sombreado();
    assert_eq!(cenario.id, "baixo-contraste-sombreado");
    assert_eq!(cenario.x_verdade, Some(320));
    let roi = Roi {
        x0: cenario.perfil.roi.x0,
        y0: cenario.perfil.roi.y0,
        largura: cenario.perfil.roi.largura,
        altura: cenario.perfil.roi.altura,
    };
    let preparada = preparar(
        cenarios::entrada(&cenario),
        ConfigPreparacao {
            roi: Some(roi),
            y_ref: Some(cenario.perfil.y_ref),
        },
    )
    .expect("extensão de baixa contrastância deve preparar em GRAY8");
    let mascara = segmentar(
        &preparada,
        &ConfigSegmentacao {
            modo: ModoSegmentacao::Global { limiar: 120 },
            fundo_min_ausencia: 140,
        },
    )
    .expect("configuração global deve ser válida");
    let x_linha = usize::try_from(320 - roi.x0).expect("x local cabe em usize");
    let x_fundo = usize::try_from(300 - roi.x0).expect("x local cabe em usize");
    let y = usize::try_from(400 - roi.y0).expect("y local cabe em usize");
    let linha = y * usize::try_from(roi.largura).expect("largura cabe em usize") + x_linha;
    let fundo = y * usize::try_from(roi.largura).expect("largura cabe em usize") + x_fundo;

    assert_eq!(mascara.pixels.len(), (roi.largura * roi.altura) as usize);
    assert!(
        mascara.pixels[linha],
        "75 deve passar pelo limiar global 120"
    );
    assert!(
        mascara.pixels[fundo],
        "105 também passa; o modo global não separa sombra"
    );
    assert!(mascara.evidencia_residual);
}

#[test]
fn local_requer_dois_flancos() {
    let roi = Roi {
        x0: 0,
        y0: 0,
        largura: 11,
        altura: 1,
    };

    let constante = vec![105; 11];
    let img_constante = imagem(&constante, 11, 1, 11, Orientacao::Normal, roi);
    assert_mascara(
        segmentar(&img_constante, &config_local(4, 2, 20.0)),
        &[false; 11],
        true,
    );

    let um_flanco = quadro_faixa(0, 3, 11);
    let img_um_flanco = imagem(&um_flanco, 11, 1, 11, Orientacao::Normal, roi);
    assert_mascara(
        segmentar(&img_um_flanco, &config_local(4, 2, 20.0)),
        &[false; 11],
        true,
    );

    let dois_flancos = quadro_faixa(4, 7, 11);
    let img_dois_flancos = imagem(&dois_flancos, 11, 1, 11, Orientacao::Normal, roi);
    let esperado = [
        false, false, false, false, true, true, true, false, false, false, false,
    ];
    assert_mascara(
        segmentar(&img_dois_flancos, &config_local(4, 2, 20.0)),
        &esperado,
        true,
    );
}

fn dados_orientados(
    largura: u32,
    altura: u32,
    stride: u32,
    orientacao: Orientacao,
    padding: u8,
) -> Vec<u8> {
    let mut dados = vec![padding; usize::try_from(stride * altura).expect("buffer cabe em usize")];
    for y in 0..altura {
        for x in 0..largura {
            let (px, py) = match orientacao {
                Orientacao::Normal => (x, y),
                Orientacao::FlipH => (largura - 1 - x, y),
                Orientacao::FlipV => (x, altura - 1 - y),
                Orientacao::Rot180 => (largura - 1 - x, altura - 1 - y),
            };
            let pixel = if (x == 320 || x == 321) && y == 4 {
                75
            } else {
                105
            };
            let indice = usize::try_from(py * stride + px).expect("índice cabe em usize");
            dados[indice] = pixel;
        }
    }
    dados
}

#[test]
fn padding_e_orientacao_nao_alteram_mascara() {
    let largura = 639;
    let altura = 8;
    let roi = Roi {
        x0: 315,
        y0: 2,
        largura: 11,
        altura: 4,
    };
    let mut referencia = None;

    for (orientacao, stride, padding) in [
        (Orientacao::Normal, 639, 0x11),
        (Orientacao::FlipH, 639, 0x22),
        (Orientacao::FlipV, 645, 0x33),
        (Orientacao::Rot180, 645, 0x44),
    ] {
        let dados = dados_orientados(largura, altura, stride, orientacao, padding);
        let copia = dados.clone();
        let imagem = imagem(&dados, largura, altura, stride, orientacao, roi);
        let mascara = segmentar(&imagem, &config_local(4, 2, 20.0))
            .expect("buffer validado e config devem segmentar");
        assert_eq!(dados, copia, "segmentar não pode alterar a entrada");
        assert_eq!(mascara.pixels.len(), 11 * 4);
        let indice_linha_320 = 2 * 11 + 5;
        let indice_linha_321 = 2 * 11 + 6;
        let indice_fundo_319 = 2 * 11 + 4;
        assert!(
            mascara.pixels[indice_linha_320] && mascara.pixels[indice_linha_321],
            "os pixels canônicos escuros (320,4) e (321,4) devem continuar candidatos"
        );
        assert!(
            !mascara.pixels[indice_fundo_319],
            "o pixel canônico de fundo (319,4) não deve virar candidato"
        );
        if let Some(ref_mascara) = &referencia {
            assert_eq!(
                &mascara, ref_mascara,
                "orientação/stride não podem mudar a máscara"
            );
        } else {
            referencia = Some(mascara);
        }
    }
}

#[test]
fn evidencia_residual_distingue_candidato_rejeitado_de_fundo_limpo() {
    let roi = Roi {
        x0: 0,
        y0: 0,
        largura: 11,
        altura: 1,
    };
    let faixa_na_borda: Vec<u8> = (0..11).map(|x| if x < 3 { 100 } else { 120 }).collect();
    let imagem_borda = imagem(&faixa_na_borda, 11, 1, 11, Orientacao::Normal, roi);
    let mut config = config_local(4, 2, 20.0);
    config.fundo_min_ausencia = 80;
    assert_mascara(segmentar(&imagem_borda, &config), &[false; 11], true);

    let fundo_claro = vec![200; 11];
    let imagem_clara = imagem(&fundo_claro, 11, 1, 11, Orientacao::Normal, roi);
    assert_mascara(segmentar(&imagem_clara, &config), &[false; 11], false);
}

#[test]
fn faixas_sombreadas_preservam_evidencia_residual() {
    for largura_faixa in [9, 40, 160] {
        let cenario = cenarios::fundo_sombreado(largura_faixa);
        assert_eq!(cenario.x_verdade, None);
        let roi = Roi {
            x0: cenario.perfil.roi.x0,
            y0: cenario.perfil.roi.y0,
            largura: cenario.perfil.roi.largura,
            altura: cenario.perfil.roi.altura,
        };
        let preparada = preparar(
            cenarios::entrada(&cenario),
            ConfigPreparacao {
                roi: Some(roi),
                y_ref: Some(cenario.perfil.y_ref),
            },
        )
        .expect("fundo sombreado deve preparar em GRAY8");
        let mascara = segmentar(&preparada, &config_local(12, 4, 20.0))
            .expect("configuração de ensaio local deve ser válida");
        assert_eq!(mascara.pixels.len(), (roi.largura * roi.altura) as usize);
        assert!(mascara.evidencia_residual);
    }
}

#[test]
fn sombra_9px_produz_faixa_candidata_sem_aprovar_gate() {
    // Caracterização adversarial: T3 segmenta candidatos, não aprova geometria.
    // A decisão de aceitação/reprovação desse vetor pertence ao gate de T4.
    let cenario = cenarios::fundo_sombreado(9);
    assert_eq!(cenario.x_verdade, None);
    let roi = Roi {
        x0: cenario.perfil.roi.x0,
        y0: cenario.perfil.roi.y0,
        largura: cenario.perfil.roi.largura,
        altura: cenario.perfil.roi.altura,
    };
    let preparada = preparar(
        cenarios::entrada(&cenario),
        ConfigPreparacao {
            roi: Some(roi),
            y_ref: Some(cenario.perfil.y_ref),
        },
    )
    .expect("vetor adversarial de sombra deve preparar em GRAY8");
    let mascara = segmentar(&preparada, &config_local(12, 4, 20.0))
        .expect("configuração de ensaio local deve ser válida");

    let linha_local =
        usize::try_from(cenario.perfil.y_ref - roi.y0).expect("y local cabe em usize");
    let coluna_inicio =
        usize::try_from(320 - 9 / 2 - roi.x0).expect("início da faixa local cabe em usize");
    let largura_roi = usize::try_from(roi.largura).expect("largura cabe em usize");
    let inicio_linha = linha_local * largura_roi;
    let faixa = &mascara.pixels[inicio_linha + coluna_inicio..inicio_linha + coluna_inicio + 9];
    assert!(
        faixa.iter().all(|pixel| *pixel),
        "a sombra forma candidato de 9 px"
    );
    assert!(!mascara.pixels[inicio_linha + coluna_inicio - 1]);
    assert!(!mascara.pixels[inicio_linha + coluna_inicio + 9]);

    let candidatos = mascara.pixels.iter().filter(|pixel| **pixel).count();
    assert_eq!(
        candidatos,
        9 * 180,
        "suporte candidato ao longo da faixa sombreada"
    );
    assert!(mascara.evidencia_residual);
}

#[test]
fn local_rejeita_parametros_invalidos() {
    let dados = vec![105; 11];
    let imagem = imagem(
        &dados,
        11,
        1,
        11,
        Orientacao::Normal,
        Roi {
            x0: 0,
            y0: 0,
            largura: 11,
            altura: 1,
        },
    );

    for config in [
        config_local(0, 2, 20.0),
        config_local(4, 0, 20.0),
        config_local(4, 2, f64::NAN),
        config_local(4, 2, f64::INFINITY),
        config_local(4, 2, 0.0),
        config_local(4, 2, -1.0),
        config_local(4, 2, 256.0),
    ] {
        assert_eq!(
            segmentar(&imagem, &config),
            Err(MotivoInvalida::Configuracao),
            "configuração inválida deve ser rejeitada: {config:?}"
        );
    }
}
