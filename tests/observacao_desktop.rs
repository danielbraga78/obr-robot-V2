use obr_robot::vision::observacao::{
    DominioGeometria, LinhaValida, MotivoInvalida, angulo, quantizar_erro, validar_linha,
};
use obr_robot::vision::preparacao::{PontoReal, Roi};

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

fn linha() -> LinhaValida {
    LinhaValida {
        x_centroide: 360.0,
        y_ref: 400,
        erro_lateral: 40,
        confianca: 0.5,
        angulo_graus: None,
    }
}

#[test]
fn quantizacao_roi_e_nao_finitos() {
    assert_eq!(quantizar_erro(320.5, 640), Ok((321, 1)));
    assert_eq!(quantizar_erro(318.5, 639), Ok((319, 0)));
    assert_eq!(quantizar_erro(0.0, 640), Ok((0, -320)));
    assert_eq!(quantizar_erro(639.0, 640), Ok((639, 319)));
    assert_eq!(quantizar_erro(0.0, 639), Ok((0, -319)));
    assert_eq!(quantizar_erro(638.0, 639), Ok((638, 319)));

    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            quantizar_erro(x, 640),
            Err(MotivoInvalida::NaoFinito),
            "x={x:?} deve ser rejeitado como não finito"
        );
    }
    for (x, largura) in [(-0.01, 640), (640.0, 640), (639.5, 640), (0.0, 0)] {
        assert!(
            quantizar_erro(x, largura).is_err(),
            "x={x} largura={largura} não pode ser quantizado"
        );
    }
}

#[test]
fn validar_linha_coerente_com_dominio_e_limiar() {
    assert_eq!(validar_linha(&linha(), dominio(), 0.5), Ok(()));

    let mut incoerente = linha();
    incoerente.erro_lateral = 39;
    assert_eq!(
        validar_linha(&incoerente, dominio(), 0.5),
        Err(MotivoInvalida::PayloadMalformado)
    );

    let mut fora_da_roi = linha();
    fora_da_roi.x_centroide = 99.0;
    fora_da_roi.erro_lateral = -221;
    assert_eq!(
        validar_linha(&fora_da_roi, dominio(), 0.5),
        Err(MotivoInvalida::GeometriaForaDoDominio)
    );

    let mut y_incoerente = linha();
    y_incoerente.y_ref = 399;
    assert_eq!(
        validar_linha(&y_incoerente, dominio(), 0.5),
        Err(MotivoInvalida::GeometriaForaDoDominio)
    );

    let mut nao_finita = linha();
    nao_finita.x_centroide = f64::NAN;
    assert_eq!(
        validar_linha(&nao_finita, dominio(), 0.5),
        Err(MotivoInvalida::NaoFinito)
    );
    let mut angulo_fora = linha();
    angulo_fora.angulo_graus = Some(90.0);
    assert_eq!(
        validar_linha(&angulo_fora, dominio(), 0.5),
        Err(MotivoInvalida::PayloadMalformado)
    );
    assert_eq!(
        validar_linha(
            &linha(),
            DominioGeometria {
                roi: Roi {
                    x0: u32::MAX,
                    largura: 1,
                    ..dominio().roi
                },
                ..dominio()
            },
            0.5,
        ),
        Err(MotivoInvalida::Aritmetica)
    );

    for limiar in [f64::NAN, f64::INFINITY, -0.01, 1.01] {
        assert_eq!(
            validar_linha(&linha(), dominio(), limiar),
            Err(MotivoInvalida::Configuracao),
            "limiar={limiar:?}"
        );
    }
    let mut confianca_baixa = linha();
    confianca_baixa.confianca = 0.499;
    assert_eq!(
        validar_linha(&confianca_baixa, dominio(), 0.5),
        Err(MotivoInvalida::PayloadMalformado)
    );
}

#[test]
fn angulo_opcional_nao_e_zero() {
    let para_direita = angulo(
        PontoReal { x: 420.0, y: 300.0 },
        PontoReal { x: 320.0, y: 400.0 },
        640,
        480,
    )
    .unwrap();
    assert!((para_direita.unwrap() - 45.0).abs() < 1e-10);

    let para_esquerda = angulo(
        PontoReal { x: 220.0, y: 300.0 },
        PontoReal { x: 320.0, y: 400.0 },
        640,
        480,
    )
    .unwrap();
    assert!((para_esquerda.unwrap() + 45.0).abs() < 1e-10);

    assert_eq!(
        angulo(
            PontoReal { x: 420.0, y: 400.0 },
            PontoReal { x: 320.0, y: 400.0 },
            640,
            480,
        ),
        Ok(None),
        "y iguais não constituem par orientado e não significam ângulo zero"
    );
    assert_eq!(
        angulo(
            PontoReal { x: 320.0, y: 400.0 },
            PontoReal { x: 420.0, y: 300.0 },
            640,
            480,
        ),
        Ok(None),
        "y invertidos não constituem par orientado"
    );
    assert_eq!(
        angulo(
            PontoReal {
                x: f64::NAN,
                y: 300.0,
            },
            PontoReal { x: 320.0, y: 400.0 },
            640,
            480,
        ),
        Err(MotivoInvalida::NaoFinito)
    );
    assert_eq!(
        angulo(
            PontoReal { x: 640.0, y: 300.0 },
            PontoReal { x: 320.0, y: 400.0 },
            640,
            480,
        ),
        Err(MotivoInvalida::GeometriaForaDoDominio)
    );
}

#[test]
fn angulo_alinhado_produz_zero() {
    assert_eq!(
        angulo(
            PontoReal { x: 320.0, y: 300.0 },
            PontoReal { x: 320.0, y: 400.0 },
            640,
            480,
        ),
        Ok(Some(0.0)),
        "par orientado vertical representa alinhamento, não ausência de ângulo"
    );
}

#[test]
fn validar_linha_respeita_bordas_da_roi_e_dominio() {
    let mut borda_inclusiva = linha();
    borda_inclusiva.x_centroide = 539.0; // x_fim - 1; ROI termina em 540 (exclusivo).
    borda_inclusiva.erro_lateral = 219;
    assert_eq!(validar_linha(&borda_inclusiva, dominio(), 0.5), Ok(()));

    let mut limite_exclusivo = linha();
    limite_exclusivo.x_centroide = 540.0; // x_fim; fora da ROI semiaberta.
    limite_exclusivo.erro_lateral = 220;
    assert_eq!(
        validar_linha(&limite_exclusivo, dominio(), 0.5),
        Err(MotivoInvalida::GeometriaForaDoDominio)
    );

    let roi_fora_do_quadro = DominioGeometria {
        roi: Roi {
            largura: 541,
            ..dominio().roi
        },
        ..dominio()
    };
    assert_eq!(
        validar_linha(&linha(), roi_fora_do_quadro, 0.5),
        Err(MotivoInvalida::Configuracao)
    );

    let referencia_fora_da_roi = DominioGeometria {
        y_ref: 480,
        ..dominio()
    };
    assert_eq!(
        validar_linha(&linha(), referencia_fora_da_roi, 0.5),
        Err(MotivoInvalida::Configuracao)
    );
}
