mod support;

use obr_robot::vision::quadro::{Formato, Orientacao};
use support::cenarios::vision_2b;
use support::cenarios::{baixo_contraste_sombreado, entrada, fundo_sombreado};

fn indice(stride: u32, x: u32, y: u32) -> usize {
    usize::try_from(y * stride + x).unwrap()
}

#[test]
fn combinacao_tem_valores_75_105() {
    let cenario = baixo_contraste_sombreado();
    let quadro = &cenario.quadro;
    assert_eq!(cenario.id, "baixo-contraste-sombreado");
    assert_eq!(cenario.x_verdade, Some(320));
    assert_eq!(cenario.perfil.roi.x0, 100);
    assert_eq!(cenario.perfil.y_ref, 400);
    assert_eq!(cenario.perfil.limiar_confianca, 0.5);

    let dentro = entrada(&cenario);
    assert_eq!(dentro.envelope.epoca_fonte.0, quadro.envelope.epoca_fonte);
    assert_eq!(
        dentro.envelope.timestamp_captura_us,
        quadro.envelope.timestamp_captura_us
    );
    assert_eq!(dentro.dados, quadro.dados.as_slice());

    assert_eq!(quadro.dados[indice(quadro.stride, 320, 400)], 75);
    assert_eq!(quadro.dados[indice(quadro.stride, 300, 400)], 105);
    assert_eq!(quadro.dados[indice(quadro.stride, 320, 250)], 100);
    assert_eq!(quadro.dados[indice(quadro.stride, 300, 250)], 140);
    assert_eq!(quadro.dados[indice(quadro.stride, 640, 400)], 0xA5);
    assert_eq!(quadro.envelope.epoca_fonte, 3);
}

#[test]
fn fundo_sombreado_sem_verdade_e_com_larguras_adversariais() {
    for largura_faixa in [9, 40, 160] {
        let cenario = fundo_sombreado(largura_faixa);
        assert_eq!(cenario.x_verdade, None, "faixa={largura_faixa}");
        assert_eq!(cenario.quadro.largura, 640);
        assert_eq!(cenario.quadro.altura, 480);
        assert_eq!(cenario.quadro.dados[indice(648, 320, 400)], 105);
        assert_eq!(cenario.quadro.dados[indice(648, 100, 400)], 140);
        assert_eq!(cenario.quadro.dados[indice(648, 640, 400)], 0xA5);

        let inicio = 320 - largura_faixa / 2;
        let fim = inicio + largura_faixa;
        for x in 0..640 {
            let esperado = if (inicio..fim).contains(&x) { 105 } else { 140 };
            assert_eq!(
                cenario.quadro.dados[indice(648, x, 400)],
                esperado,
                "faixa={largura_faixa}, x={x}"
            );
        }
    }
}

#[test]
fn entrada_preserva_metadados_sem_normalizar_formatos_invalidos() {
    for formato in [Formato::Gray8, Formato::Rgb24, Formato::Yuv420] {
        for orientacao in [
            Orientacao::Normal,
            Orientacao::Rot180,
            Orientacao::FlipH,
            Orientacao::FlipV,
        ] {
            let mut cenario = baixo_contraste_sombreado();
            cenario.quadro.formato = match formato {
                Formato::Gray8 => vision_2b::Formato::Gray8,
                Formato::Rgb24 => vision_2b::Formato::Rgb24,
                Formato::Yuv420 => vision_2b::Formato::Yuv420,
            };
            cenario.quadro.orientacao = match orientacao {
                Orientacao::Normal => vision_2b::Orientacao::Normal,
                Orientacao::Rot180 => vision_2b::Orientacao::Rot180,
                Orientacao::FlipH => vision_2b::Orientacao::FlipH,
                Orientacao::FlipV => vision_2b::Orientacao::FlipV,
            };
            cenario.quadro.canais = 3;
            let quadro = &cenario.quadro;
            let adaptada = entrada(&cenario);

            assert_eq!(adaptada.formato, formato);
            assert_eq!(adaptada.orientacao, orientacao);
            assert_eq!(adaptada.canais, 3);
            assert_eq!(adaptada.largura, quadro.largura);
            assert_eq!(adaptada.altura, quadro.altura);
            assert_eq!(adaptada.stride, quadro.stride);
            assert_eq!(adaptada.envelope.epoca_fonte.0, quadro.envelope.epoca_fonte);
            assert_eq!(
                adaptada.envelope.timestamp_captura_us,
                quadro.envelope.timestamp_captura_us
            );
            assert_eq!(adaptada.dados, quadro.dados.as_slice());
        }
    }
}
