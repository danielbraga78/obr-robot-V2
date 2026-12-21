use obr_robot::vision::observacao::{
    DominioGeometria, LinhaValida, MotivoInvalida, angulo, validar_linha,
};
use obr_robot::vision::preparacao::{PontoReal, Roi};

fn validar_angulo(angulo_graus: f64) -> Result<(), MotivoInvalida> {
    let dominio = DominioGeometria {
        largura: 640,
        altura: 480,
        roi: Roi {
            x0: 100,
            y0: 200,
            largura: 440,
            altura: 280,
        },
        y_ref: 400,
    };
    let linha = LinhaValida {
        x_centroide: 360.0,
        y_ref: 400,
        erro_lateral: 40,
        confianca: 0.5,
        angulo_graus: Some(angulo_graus),
    };
    validar_linha(&linha, dominio, 0.5)
}

#[test]
fn menos_noventa_e_rejeitado_pelo_contrato_de_dominio_aberto() {
    assert_eq!(
        validar_angulo(-90.0),
        Err(MotivoInvalida::PayloadMalformado),
        "FASE-1B exige ângulo presente no domínio aberto (-90,90)"
    );
}

#[test]
fn primeiro_f64_interior_acima_de_menos_noventa_e_aceito() {
    let interior = (-90.0_f64).next_up();
    assert!(interior > -90.0 && interior < 90.0);
    assert_eq!(validar_angulo(interior), Ok(()));
}

#[test]
fn calculo_arredondado_para_menos_noventa_invalida_em_vez_de_saturar_ou_omitir() {
    // Ambos os pontos estão no quadro 2x2 e o par é estritamente orientado em y.
    let dy = f64::from_bits(1);
    assert!(dy > 0.0 && dy < 1.0);
    let representado = (-1.0_f64).atan2(dy) * (180.0 / std::f64::consts::PI);
    assert_eq!(representado, -90.0, "precondição numérica da fixture");
    assert_eq!(
        angulo(
            PontoReal { x: 0.0, y: 0.0 },
            PontoReal { x: 1.0, y: dy },
            2,
            2,
        ),
        Err(MotivoInvalida::GeometriaForaDoDominio),
    );
}

#[test]
fn calculo_arredondado_para_mais_noventa_invalida_em_vez_de_saturar_ou_omitir() {
    let dy = f64::from_bits(1);
    assert!(dy > 0.0 && dy < 1.0);
    let representado = 1.0_f64.atan2(dy) * (180.0 / std::f64::consts::PI);
    assert_eq!(representado, 90.0, "precondição numérica da fixture");
    assert_eq!(
        angulo(
            PontoReal { x: 1.0, y: 0.0 },
            PontoReal { x: 0.0, y: dy },
            2,
            2,
        ),
        Err(MotivoInvalida::GeometriaForaDoDominio),
    );
}

#[test]
fn calculo_de_inclinacoes_interiores_preserva_presenca_e_sinal() {
    // Separação ainda pequena, mas suficiente para não arredondar a +/-90.
    for (x_distante, x_proximo, sinal) in [(0.0, 1.0, -1.0), (1.0, 0.0, 1.0)] {
        let resultado = angulo(
            PontoReal {
                x: x_distante,
                y: 0.0,
            },
            PontoReal {
                x: x_proximo,
                y: 1e-12,
            },
            2,
            2,
        )
        .expect("par finito dentro do quadro")
        .expect("par orientado deve produzir ângulo presente");
        assert!(resultado > -90.0 && resultado < 90.0);
        assert!(resultado * sinal > 89.0, "resultado={resultado:?}");
    }
}

#[test]
fn calculo_rejeita_nan_e_ambos_infinitos_em_cada_coordenada() {
    for valor in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for coordenada in 0..4 {
            let mut distante = PontoReal { x: 0.0, y: 0.0 };
            let mut proximo = PontoReal { x: 1.0, y: 1.0 };
            match coordenada {
                0 => distante.x = valor,
                1 => distante.y = valor,
                2 => proximo.x = valor,
                3 => proximo.y = valor,
                _ => unreachable!(),
            }
            assert_eq!(
                angulo(distante, proximo, 2, 2),
                Err(MotivoInvalida::NaoFinito),
                "valor={valor:?}, coordenada={coordenada}",
            );
        }
    }
}
