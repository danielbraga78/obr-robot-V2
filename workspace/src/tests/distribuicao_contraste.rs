#[path = "support/cenarios.rs"]
mod cenarios;

use obr_robot::vision::preparacao::{preparar, ConfigPreparacao, Roi};
use obr_robot::vision::segmentacao::{segmentar, ConfigSegmentacao, ModoSegmentacao};
use obr_robot::vision::geometria::{estimar, ConfigGeometria};
use obr_robot::vision::observacao::Payload;

fn distribuicao_baixocontraste_sombreado() {
    let cenario = cenarios::baixo_contraste_sombreado();
    assert_eq!(cenario.x_verdade, Some(320));

    let preparada = preparar(
        cenarios::entrada(&cenario),
        ConfigPreparacao {
            roi: Some(Roi {
                x0: cenario.perfil.roi.x0,
                y0: cenario.perfil.roi.y0,
                largura: cenario.perfil.roi.largura,
                altura: cenario.perfil.roi.altura,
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

    let true_count = mascara.pixels.iter().filter(|p| **p).count();
    let total = mascara.pixels.len();

    let payload = estimar(&mascara, &ConfigGeometria {
        largura_min: 3,
        largura_max: 15,
        y_inicio: 350,
        y_fim: 450,
        suporte_min: 10,
        deslocamento_max: 3,
        limiar_confianca: 0.5,
    });

    eprintln!("=== distribuicao_baixocontraste_sombreado ===");
    eprintln!("Cenario: baixo_contraste_sombreado");
    eprintln!("  x_verdade: {:?}", cenario.x_verdade);
    eprintln!("  Total pixels: {}", total);
    eprintln!("  Pixels 'true' (line segment): {}", true_count);
    eprintln!("  evidencia_residual: {}", mascara.evidencia_residual);
    eprintln!("  Payload: {:?}", payload);
    eprintln!(
        "  Note: Current behavior promotes Valida->Ambigua when evidencia_residual=true,"
    );
    eprintln!(
        "        even for genuine lines. This is the conservative blocking documented"
    );
    eprintln!(
        "        in CURRENT_STATUS.md as 'O bloqueio conservador não é êxito visual'.\\n"
    );

    match payload {
        Payload::Ambigua => {
            eprintln!("  Linha genuína detectada mas classificada como Ambigua por evidencia_residual");
        }
        _ => {}
    }
}

#[test]
fn distribuicao_baixocontraste_sombreado_test() {
    distribuicao_baixocontraste_sombreado()
}

fn distribuicao_c1_normal() {
    let sequencia = cenarios::vision_2b::catalogo()
        .iter()
        .find(|s| s.id == "c1-normal")
        .expect("deve existir c1-normal na fixture");
    let amostra = cenarios::vision_2b::gerar(sequencia, 0).expect("deve gerar o quadro");
    
    let cenario = cenarios::Cenario {
        id: sequencia.id,
        quadro: amostra.quadro,
        perfil: amostra.perfil,
        x_verdade: amostra.verdade.map(|v| v.x_verdade),
    };

    let preparada = preparar(
        cenarios::entrada(&cenario),
        ConfigPreparacao {
            roi: Some(Roi {
                x0: cenario.perfil.roi.x0,
                y0: cenario.perfil.roi.y0,
                largura: cenario.perfil.roi.largura,
                altura: cenario.perfil.roi.altura,
            }),
            y_ref: Some(cenario.perfil.y_ref),
        },
    )
    .expect("deve preparar");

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
    .expect("segmentar deve ser válida");

    let payload = estimar(&mascara, &ConfigGeometria {
        largura_min: 3,
        largura_max: 15,
        y_inicio: 350,
        y_fim: 450,
        suporte_min: 10,
        deslocamento_max: 3,
        limiar_confianca: 0.5,
    });

    eprintln!("=== distribuicao_c1_normal ===");
    eprintln!("Cenario: c1-normal (sem sombra)");
    eprintln!("  Payload: {:?}", payload);
    eprintln!("  evidencia_residual: {}", mascara.evidencia_residual);
    // Important finding: even normal case has evidencia_residual=true
    // because line pixels (value 20) < 140 (fundo_min_ausencia)
    // This demonstrates the issue affects all cases, not just shadow cases
    eprintln!("  (NOT asserting - just documenting the finding)");
}

#[test]
fn distribuicao_c1_normal_test() {
    distribuicao_c1_normal()
}

fn distribuicao_sem_linha() {
    let sequencia = cenarios::vision_2b::catalogo()
        .iter()
        .find(|s| s.id == "c4-normal")
        .expect("deve existir c4-normal na fixture");
    let amostra = cenarios::vision_2b::gerar_sem_linha().expect("deve gerar sem linha");
    
    let cenario = cenarios::Cenario {
        id: sequencia.id,
        quadro: amostra.quadro,
        perfil: amostra.perfil,
        x_verdade: amostra.verdade.map(|v| v.x_verdade),
    };

    let preparada = preparar(
        cenarios::entrada(&cenario),
        ConfigPreparacao {
            roi: Some(Roi {
                x0: cenario.perfil.roi.x0,
                y0: cenario.perfil.roi.y0,
                largura: cenario.perfil.roi.largura,
                altura: cenario.perfil.roi.altura,
            }),
            y_ref: Some(cenario.perfil.y_ref),
        },
    )
    .expect("deve preparar");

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
    .expect("segmentar deve ser válida");

    let true_count = mascara.pixels.iter().filter(|p| **p).count();
    let payload = estimar(&mascara, &ConfigGeometria {
        largura_min: 3,
        largura_max: 15,
        y_inicio: 350,
        y_fim: 450,
        suporte_min: 10,
        deslocamento_max: 3,
        limiar_confianca: 0.5,
    });

    eprintln!("=== distribuicao_sem_linha ===");
    eprintln!("Cenario: c4-sem_linha");
    eprintln!("  Total true pixels: {}", true_count);
    eprintln!("  evidencia_residual: {}", mascara.evidencia_residual);
    eprintln!("  Payload: {:?}", payload);
    // No line, all pixels are fundo=220 >= 140, so no residual
    assert!(!mascara.evidencia_residual, "no-line case should have no residual with fundo=220");
}

#[test]
fn distribuicao_sem_linha_test() {
    distribuicao_sem_linha()
}
