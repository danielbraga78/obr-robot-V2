#[path = "fixtures/vision_2b.rs"]
mod fixture;

use fixture::{
    Caso, FixtureError, Formato, Luz, Orientacao, catalogo, gerar, gerar_sem_linha, reorientar,
};
use std::collections::HashSet;

const LARGURA: usize = 640;
const ALTURA: usize = 480;
const STRIDE: usize = 648;
const ROI_X0: u32 = 100;
const ROI_Y0: u32 = 200;

fn sequencia(caso: Caso, luz: Luz) -> &'static fixture::Sequencia {
    catalogo()
        .iter()
        .find(|seq| seq.caso == caso && seq.luz == luz)
        .expect("sequência deve estar no catálogo")
}

fn pixel(amostra: &fixture::Amostra, x: usize, y: usize) -> u8 {
    amostra.quadro.dados[y * STRIDE + x]
}

fn assert_linha(amostra: &fixture::Amostra, y: usize, centro: usize) {
    for x in 0..LARGURA {
        let esperado = if x.abs_diff(centro) <= 4 { 20 } else { 220 };
        assert_eq!(pixel(amostra, x, y), esperado, "pixel ({x},{y})");
    }
}

fn verdade_esperada(caso: Caso, indice: u32) -> u32 {
    let delta = i64::from(indice % 5) - 2;
    match caso {
        Caso::C1 | Caso::C5A | Caso::InclinadaDireita | Caso::InclinadaEsquerda => 320,
        Caso::C2Esquerda => 280,
        Caso::C2Direita => 360,
        Caso::C3 => u32::try_from(280 + delta).unwrap(),
        Caso::C4 => u32::try_from(359 - delta).unwrap(),
        Caso::SemLinha => panic!("SemLinha não é uma janela métrica"),
    }
}

fn assert_metadados(amostra: &fixture::Amostra, seq: &fixture::Sequencia, indice: u32) {
    let captura = 1_000_000_u64 + u64::from(indice) * 33_333;
    assert_eq!(amostra.indice, indice);
    assert_eq!(amostra.quadro.envelope.epoca_fonte, seq.epoca_fonte);
    assert_eq!(amostra.quadro.envelope.timestamp_captura_us, captura);
    assert_eq!(amostra.quadro.formato, Formato::Gray8);
    assert_eq!(amostra.quadro.largura, 640);
    assert_eq!(amostra.quadro.altura, 480);
    assert_eq!(amostra.quadro.stride, 648);
    assert_eq!(amostra.quadro.canais, 1);
    assert_eq!(amostra.quadro.orientacao, Orientacao::Normal);
    assert_eq!(amostra.perfil.roi.x0, 100);
    assert_eq!(amostra.perfil.roi.y0, 200);
    assert_eq!(amostra.perfil.roi.largura, 440);
    assert_eq!(amostra.perfil.roi.altura, 280);
    assert_eq!(amostra.perfil.y_ref, 400);
    assert_eq!(amostra.perfil.limiar_confianca, 0.5);
    assert_eq!(amostra.perfil.idade_maxima_us, 200_000);
    assert_eq!(amostra.agora_us, captura + 10_000);
    let verdade = amostra.verdade.expect("verdade geométrica métrica");
    let x_esperado = verdade_esperada(seq.caso, indice);
    assert_eq!(verdade.x_verdade, x_esperado);
    assert_eq!(verdade.deslocamento_d, i64::from(x_esperado) - 320);
}

#[test]
fn catalogo_e_janelas() {
    let catalogo = catalogo();
    assert_eq!(catalogo.len(), 20);

    let ids: HashSet<_> = catalogo.iter().map(|seq| seq.id).collect();
    let epocas: HashSet<_> = catalogo.iter().map(|seq| seq.epoca_fonte).collect();
    assert_eq!(ids.len(), 20, "IDs devem ser únicos");
    assert_eq!(epocas.len(), 20, "épocas devem ser únicas");
    assert_eq!(epocas, (1..=20).collect());
    assert!(catalogo.iter().all(|seq| seq.caso != Caso::SemLinha));

    let ordem_esperada = [
        (Caso::C1, Luz::Normal),
        (Caso::C1, Luz::Sombra),
        (Caso::C1, Luz::BaixoContraste),
        (Caso::C2Esquerda, Luz::Normal),
        (Caso::C2Esquerda, Luz::Sombra),
        (Caso::C2Esquerda, Luz::BaixoContraste),
        (Caso::C2Direita, Luz::Normal),
        (Caso::C2Direita, Luz::Sombra),
        (Caso::C2Direita, Luz::BaixoContraste),
        (Caso::C3, Luz::Normal),
        (Caso::C3, Luz::Sombra),
        (Caso::C3, Luz::BaixoContraste),
        (Caso::C4, Luz::Normal),
        (Caso::C4, Luz::Sombra),
        (Caso::C4, Luz::BaixoContraste),
        (Caso::C5A, Luz::Normal),
        (Caso::C5A, Luz::Sombra),
        (Caso::C5A, Luz::BaixoContraste),
        (Caso::InclinadaDireita, Luz::Normal),
        (Caso::InclinadaEsquerda, Luz::Normal),
    ];
    let ordem_real: Vec<_> = catalogo.iter().map(|seq| (seq.caso, seq.luz)).collect();
    assert_eq!(ordem_real, ordem_esperada);
    assert_eq!(
        catalogo
            .iter()
            .filter(|seq| seq.caso != Caso::InclinadaDireita && seq.caso != Caso::InclinadaEsquerda)
            .count(),
        18
    );

    for seq in catalogo {
        for indice in 0..20 {
            let amostra = gerar(seq, indice).expect("índice válido");
            assert_metadados(&amostra, seq, indice);
        }
        assert!(matches!(gerar(seq, 20), Err(FixtureError::Indice)));
    }
    assert!(matches!(
        gerar(&catalogo[0], u32::MAX),
        Err(FixtureError::Indice)
    ));
}

#[test]
fn repetibilidade_e_envelope() {
    let seq = sequencia(Caso::C3, Luz::Normal);
    let dezenove = gerar(seq, 19).unwrap();
    let dois = gerar(seq, 2).unwrap();
    let dois_novamente = gerar(seq, 2).unwrap();
    let dezenove_novamente = gerar(seq, 19).unwrap();
    assert_eq!(dois, dois_novamente);
    assert_eq!(dezenove, dezenove_novamente);
    assert_eq!(dois.indice, 2);
    assert_eq!(dezenove.indice, 19);

    for (indice, amostra) in [(2_u32, &dois), (19, &dezenove)] {
        let captura = 1_000_000_u64 + u64::from(indice) * 33_333;
        assert_eq!(amostra.quadro.envelope.epoca_fonte, seq.epoca_fonte);
        assert_eq!(amostra.quadro.envelope.timestamp_captura_us, captura);
        assert_eq!(amostra.agora_us, captura + 10_000);
        assert_eq!(
            amostra.agora_us - amostra.quadro.envelope.timestamp_captura_us,
            10_000
        );
    }
}

#[test]
fn layout_e_padding() {
    let amostra = gerar(sequencia(Caso::C1, Luz::Normal), 0).unwrap();
    assert_eq!(amostra.quadro.formato, Formato::Gray8);
    assert_eq!(amostra.quadro.largura, 640);
    assert_eq!(amostra.quadro.altura, 480);
    assert_eq!(amostra.quadro.stride, 648);
    assert_eq!(amostra.quadro.canais, 1);
    assert_eq!(amostra.quadro.dados.len(), 311_040);

    for y in 0..ALTURA {
        for x in LARGURA..STRIDE {
            assert_eq!(
                amostra.quadro.dados[y * STRIDE + x],
                0xA5,
                "padding ({x},{y})"
            );
        }
    }
    assert_eq!(
        &amostra.quadro.dados[479 * STRIDE + 640..480 * STRIDE],
        &[0xA5; 8]
    );
}

#[test]
fn oraculo_geometrico() {
    let c1 = gerar(sequencia(Caso::C1, Luz::Normal), 0).unwrap();
    assert_linha(&c1, 400, 320);

    let c2_esquerda = gerar(sequencia(Caso::C2Esquerda, Luz::Normal), 0).unwrap();
    for x in 276..=284 {
        assert_eq!(pixel(&c2_esquerda, x, 400), 20);
    }
    assert_eq!(pixel(&c2_esquerda, 275, 400), 220);
    assert_eq!(pixel(&c2_esquerda, 285, 400), 220);

    let c2 = gerar(sequencia(Caso::C2Direita, Luz::Normal), 0).unwrap();
    for x in 356..=364 {
        assert_eq!(pixel(&c2, x, 400), 20);
    }
    assert_eq!(pixel(&c2, 355, 400), 220);
    assert_eq!(pixel(&c2, 365, 400), 220);

    let c3 = gerar(sequencia(Caso::C3, Luz::Normal), 2).unwrap();
    assert_linha(&c3, 400, 280);
    assert_linha(&c3, 300, 274);
    assert_linha(&c3, 200, 255);

    let c4 = gerar(sequencia(Caso::C4, Luz::Normal), 2).unwrap();
    assert_linha(&c4, 400, 359);
    assert_linha(&c4, 300, 365);
    assert_linha(&c4, 200, 384);

    let c5a = gerar(sequencia(Caso::C5A, Luz::Normal), 0).unwrap();
    assert_eq!(pixel(&c5a, 320, 400), 20);
    assert_eq!(pixel(&c5a, 400, 280), 20);
    assert_eq!(pixel(&c5a, 400, 400), 220);
    assert_eq!(pixel(&c5a, 320, 200), 220);
}

#[test]
fn oraculo_fotometrico() {
    let normal = gerar(sequencia(Caso::C1, Luz::Normal), 0).unwrap();
    let sombra = gerar(sequencia(Caso::C1, Luz::Sombra), 0).unwrap();
    let baixo = gerar(sequencia(Caso::C1, Luz::BaixoContraste), 0).unwrap();

    assert_eq!(pixel(&normal, 10, 10), 220);
    assert_eq!(pixel(&sombra, 10, 10), 220);
    assert_eq!(pixel(&baixo, 10, 10), 140);
    assert_eq!(pixel(&normal, 320, 400), 20);
    assert_eq!(pixel(&sombra, 320, 400), 15);
    assert_eq!(pixel(&baixo, 320, 400), 100);
    assert_eq!(pixel(&sombra, 250, 300), 165);
    for x in LARGURA..STRIDE {
        assert_eq!(sombra.quadro.dados[479 * STRIDE + x], 0xA5);
    }
}

#[test]
fn espelho_e_orientacoes() {
    let orientacoes = [
        Orientacao::Normal,
        Orientacao::Rot180,
        Orientacao::FlipH,
        Orientacao::FlipV,
    ];
    for luz in [Luz::Normal, Luz::Sombra, Luz::BaixoContraste] {
        let c3 = gerar(sequencia(Caso::C3, luz), 2).unwrap();
        let c4 = gerar(sequencia(Caso::C4, luz), 2).unwrap();
        for y in 0..ALTURA {
            for x in 0..LARGURA {
                assert_eq!(pixel(&c4, x, y), pixel(&c3, LARGURA - 1 - x, y));
            }
        }

        for destino in orientacoes {
            let orientada = reorientar(&c3, destino).unwrap();
            assert_eq!(orientada.quadro.orientacao, destino);
            assert_eq!(orientada.quadro.envelope, c3.quadro.envelope);
            assert_eq!(orientada.perfil, c3.perfil);
            assert_eq!(orientada.verdade, c3.verdade);
            assert_eq!(orientada.indice, c3.indice);
            assert_eq!(orientada.agora_us, c3.agora_us);
            assert_eq!(orientada.perfil.roi.x0, ROI_X0);
            assert_eq!(orientada.perfil.roi.y0, ROI_Y0);
            assert_eq!(orientada.perfil.roi.largura, 440);
            assert_eq!(orientada.perfil.roi.altura, 280);

            for y in 0..ALTURA {
                for x in 0..LARGURA {
                    let (bx, by) = match destino {
                        Orientacao::Normal => (x, y),
                        Orientacao::Rot180 => (LARGURA - 1 - x, ALTURA - 1 - y),
                        Orientacao::FlipH => (LARGURA - 1 - x, y),
                        Orientacao::FlipV => (x, ALTURA - 1 - y),
                    };
                    assert_eq!(pixel(&orientada, bx, by), pixel(&c3, x, y));
                }
                for x in LARGURA..STRIDE {
                    assert_eq!(orientada.quadro.dados[y * STRIDE + x], 0xA5);
                }
            }
        }
    }
}

#[test]
fn inclinacao_e_ausencia() {
    for (caso, centro_y300) in [
        (Caso::InclinadaDireita, 345),
        (Caso::InclinadaEsquerda, 295),
    ] {
        let amostra = gerar(sequencia(caso, Luz::Normal), 0).unwrap();
        assert_linha(&amostra, 300, centro_y300);
        assert_linha(&amostra, 400, 320);
        assert_eq!(amostra.verdade.unwrap().x_verdade, 320);
    }

    let sem_linha = gerar_sem_linha().unwrap();
    assert_eq!(sem_linha.quadro.envelope.epoca_fonte, 21);
    assert_eq!(sem_linha.indice, 0);
    assert_eq!(sem_linha.verdade, None);
    for y in 0..ALTURA {
        for x in 0..LARGURA {
            assert_eq!(pixel(&sem_linha, x, y), 220);
        }
    }
}

#[test]
fn verdade_nao_e_erro() {
    let amostra = gerar(sequencia(Caso::C2Direita, Luz::Normal), 0).unwrap();
    let verdade = amostra.verdade.unwrap();
    let x_detectado = verdade.x_verdade;
    let erro_lateral = i64::from(x_detectado) - 320;
    let e_vis = i64::from(x_detectado) - i64::from(verdade.x_verdade);
    assert_eq!(x_detectado, 360);
    assert_eq!(erro_lateral, 40);
    assert_eq!(verdade.deslocamento_d, 40);
    assert_eq!(e_vis, 0);

    let roi_nao_centrada = fixture::Roi {
        x0: 100,
        y0: 200,
        largura: 400,
        altura: 280,
    };
    let x_global = 300_u32;
    let x_local = x_global - roi_nao_centrada.x0;
    assert_eq!(x_local, 200);
    assert_eq!(i64::from(x_global) - 320, -20);
}

#[test]
fn orientacao_de_entrada_invalida() {
    let mut amostra = gerar(sequencia(Caso::C1, Luz::Normal), 0).unwrap();
    amostra.quadro.orientacao = Orientacao::FlipH;
    assert!(matches!(
        reorientar(&amostra, Orientacao::Rot180),
        Err(FixtureError::Geometria)
    ));
}

#[test]
fn receitas_fotometricas_nao_mutam_padding() {
    for seq in catalogo() {
        let amostra = gerar(seq, 7).unwrap();
        for y in 0..ALTURA {
            let inicio = y * STRIDE + LARGURA;
            assert_eq!(&amostra.quadro.dados[inicio..(y + 1) * STRIDE], &[0xA5; 8]);
        }
    }
}
