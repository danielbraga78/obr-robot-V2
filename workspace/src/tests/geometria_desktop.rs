use obr_robot::vision::geometria::{ConfigGeometria, estimar};
use obr_robot::vision::observacao::{DominioGeometria, MotivoInvalida, Payload};
use obr_robot::vision::preparacao::{ConfigPreparacao, Roi, preparar};
use obr_robot::vision::segmentacao::{ConfigSegmentacao, Mascara, ModoSegmentacao, segmentar};

#[path = "support/cenarios.rs"]
mod cenarios;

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

fn config() -> ConfigGeometria {
    ConfigGeometria {
        largura_min: 3,
        largura_max: 15,
        y_inicio: 350,
        y_fim: 450,
        suporte_min: 10,
        deslocamento_max: 3,
        limiar_confianca: 0.5,
    }
}

fn mascara_com_trilhas(trilhas: &[(u32, u32, u32, u32)], evidencia_residual: bool) -> Mascara {
    let dominio = dominio();
    let mut pixels = vec![false; (dominio.roi.largura * dominio.roi.altura) as usize];
    for &(x_global, largura, y_inicio, y_fim) in trilhas {
        for y_global in y_inicio..y_fim {
            if y_global < dominio.roi.y0 || y_global >= dominio.roi.y0 + dominio.roi.altura {
                continue;
            }
            for x in x_global..x_global + largura {
                let x_local = usize::try_from(x - dominio.roi.x0).expect("x local válido");
                let y_local = usize::try_from(y_global - dominio.roi.y0).expect("y local válido");
                let indice = y_local * dominio.roi.largura as usize + x_local;
                pixels[indice] = true;
            }
        }
    }
    Mascara {
        dominio,
        pixels,
        evidencia_residual,
    }
}

fn assert_ambigua(payload: Payload) {
    assert_eq!(payload, Payload::Ambigua);
}

#[test]
fn trilha_unica_em_y_ref() {
    for (x, erro_esperado) in [(360, 40), (280, -40)] {
        let mascara = mascara_com_trilhas(&[(x - 1, 3, 350, 450)], false);
        let Payload::Valida(linha) = estimar(&mascara, &config()) else {
            panic!("a trilha única em x={x} deve produzir Valida");
        };
        assert_eq!(linha.x_centroide, f64::from(x));
        assert_eq!(linha.y_ref, 400);
        assert_eq!(linha.erro_lateral, erro_esperado);
        assert_eq!(linha.confianca, 1.0);
        assert_eq!(linha.angulo_graus, Some(0.0));
    }
}

#[test]
fn confianca_no_limiar_e_aceita_e_abaixo_e_ambigua() {
    // 50 de 100 linhas, incluindo y_ref, corresponde exatamente ao limiar.
    let no_limiar = mascara_com_trilhas(&[(359, 3, 351, 401)], false);
    let Payload::Valida(linha) = estimar(&no_limiar, &config()) else {
        panic!("confiança exatamente 0,5 deve ser aceita");
    };
    assert_eq!(linha.confianca, 0.5);

    let abaixo = mascara_com_trilhas(&[(359, 3, 352, 401)], false);
    assert_ambigua(estimar(&abaixo, &config()));
}

#[test]
fn nao_escolhe_ramo_ou_trilhas_incompativeis() {
    let duas_trilhas = mascara_com_trilhas(&[(279, 3, 350, 450), (359, 3, 350, 450)], false);
    assert_ambigua(estimar(&duas_trilhas, &config()));

    let mut divisao = mascara_com_trilhas(&[(299, 3, 350, 400), (299, 3, 400, 450)], false);
    for y in 400..450 {
        for x in 339..342 {
            let indice = (y - 200) as usize * 440 + (x - 100) as usize;
            divisao.pixels[indice] = true;
        }
    }
    assert_ambigua(estimar(&divisao, &config()));
}

#[test]
fn ausente_ambigua_residual_e_roi_toda_escura() {
    let vazia = mascara_com_trilhas(&[], false);
    assert_eq!(estimar(&vazia, &config()), Payload::Ausente);

    let residual = mascara_com_trilhas(&[], true);
    assert_ambigua(estimar(&residual, &config()));

    let dominio = dominio();
    let toda_escura = Mascara {
        dominio,
        pixels: vec![true; (dominio.roi.largura * dominio.roi.altura) as usize],
        evidencia_residual: true,
    };
    assert_ambigua(estimar(&toda_escura, &config()));
}

#[test]
fn mascara_invalida_retorna_invalida() {
    let mut tamanho_invalido = mascara_com_trilhas(&[], true);
    tamanho_invalido.pixels.pop();
    assert_eq!(
        estimar(&tamanho_invalido, &config()),
        Payload::Invalida {
            motivo: MotivoInvalida::Configuracao
        }
    );

    let mut dominio_invalido = mascara_com_trilhas(&[], true);
    dominio_invalido.dominio.y_ref = 500;
    assert!(matches!(
        estimar(&dominio_invalido, &config()),
        Payload::Invalida { .. }
    ));
}

#[test]
fn fundo_sombreado_nunca_valida() {
    let cenario = cenarios::fundo_sombreado(9);
    assert_eq!(cenario.id, "fundo-sombreado-9px");
    assert_eq!(cenario.x_verdade, None);
    let roi = cenario.perfil.roi;
    let preparada = preparar(
        cenarios::entrada(&cenario),
        ConfigPreparacao {
            roi: Some(Roi {
                x0: roi.x0,
                y0: roi.y0,
                largura: roi.largura,
                altura: roi.altura,
            }),
            y_ref: Some(cenario.perfil.y_ref),
        },
    )
    .expect("vetor de sombra deve preparar em GRAY8");
    let mascara = segmentar(
        &preparada,
        &ConfigSegmentacao {
            modo: ModoSegmentacao::Local {
                raio: 12,
                vizinhanca: 4,
                contraste_min: 20.0,
            },
            fundo_min_ausencia: 140,
        },
    )
    .expect("configuração de segmentação do ensaio deve ser válida");
    assert_eq!(
        mascara.pixels.iter().filter(|pixel| **pixel).count(),
        9 * 180
    );

    let resultado = estimar(&mascara, &config());
    assert!(
        !matches!(resultado, Payload::Valida(_)),
        "fundo sombreado sem linha real foi aceito como Valida: {resultado:?}"
    );
}

#[test]
fn linha_real_sob_sombra_baixo_contraste_fica_registrada() {
    let cenario = cenarios::baixo_contraste_sombreado();
    assert_eq!(cenario.x_verdade, Some(320));
    let roi = cenario.perfil.roi;
    let preparada = preparar(
        cenarios::entrada(&cenario),
        ConfigPreparacao {
            roi: Some(Roi {
                x0: roi.x0,
                y0: roi.y0,
                largura: roi.largura,
                altura: roi.altura,
            }),
            y_ref: Some(cenario.perfil.y_ref),
        },
    )
    .expect("vetor combinado deve preparar em GRAY8");
    let mascara = segmentar(
        &preparada,
        &ConfigSegmentacao {
            modo: ModoSegmentacao::Local {
                raio: 12,
                vizinhanca: 4,
                contraste_min: 20.0,
            },
            fundo_min_ausencia: 140,
        },
    )
    .expect("configuração de segmentação do ensaio deve ser válida");
    assert!(
        mascara.evidencia_residual,
        "pixels reais da linha abaixo de fundo_min_ausencia são evidência residual"
    );
    let payload = estimar(&mascara, &config());
    let Payload::Valida(linha) = payload else {
        panic!("a linha real da extensão deve ser comparada com sua verdade: {payload:?}");
    };
    assert_eq!(linha.x_centroide, 320.0);
}

#[test]
fn medir_resultados_das_receitas_genuinas_2b() {
    let mut residuais = 0;
    let mut validas = 0;
    let mut ambiguas = 0;
    let mut invalidas = 0;
    let mut ausentes = 0;

    for sequencia in cenarios::vision_2b::catalogo() {
        let amostra = cenarios::vision_2b::gerar(sequencia, 0)
            .expect("cada receita catalogada deve gerar um quadro genuíno");
        let cenario = cenarios::Cenario {
            id: sequencia.id,
            quadro: amostra.quadro,
            perfil: amostra.perfil,
            x_verdade: amostra.verdade.map(|verdade| verdade.x_verdade),
        };
        assert!(
            cenario.x_verdade.is_some(),
            "{} deve ter verdade",
            cenario.id
        );
        let roi = cenario.perfil.roi;
        let preparada = preparar(
            cenarios::entrada(&cenario),
            ConfigPreparacao {
                roi: Some(Roi {
                    x0: roi.x0,
                    y0: roi.y0,
                    largura: roi.largura,
                    altura: roi.altura,
                }),
                y_ref: Some(cenario.perfil.y_ref),
            },
        )
        .expect("receita genuína deve preparar em GRAY8");
        let mascara = segmentar(
            &preparada,
            &ConfigSegmentacao {
                modo: ModoSegmentacao::Local {
                    raio: 12,
                    vizinhanca: 4,
                    contraste_min: 20.0,
                },
                fundo_min_ausencia: 140,
            },
        )
        .expect("perfil local fixado deve segmentar a receita");
        let resultado = estimar(&mascara, &config());

        if mascara.evidencia_residual {
            residuais += 1;
            assert!(
                !matches!(resultado, Payload::Valida(_)),
                "{}: evidência residual não pode produzir Valida: {resultado:?}",
                cenario.id
            );
        }
        match resultado {
            Payload::Valida(_) => validas += 1,
            Payload::Ambigua => ambiguas += 1,
            Payload::Invalida { .. } => invalidas += 1,
            Payload::Ausente => ausentes += 1,
        }
        println!(
            "{}: {:?}, residual={}",
            cenario.id, resultado, mascara.evidencia_residual
        );
    }

    assert_eq!(validas + ambiguas + invalidas + ausentes, 20);
    println!(
        "receitas genuínas: total=20, residual={residuais}, Valida={validas}, Ambigua={ambiguas}, Invalida={invalidas}, Ausente={ausentes}"
    );
}

#[test]
fn config_geometria_invalida_retorna_invalida() {
    let mascara = mascara_com_trilhas(&[(359, 3, 350, 450)], true);
    let mut invalida = config();
    invalida.limiar_confianca = f64::NAN;
    assert_eq!(
        estimar(&mascara, &invalida),
        Payload::Invalida {
            motivo: MotivoInvalida::Configuracao
        }
    );
}
