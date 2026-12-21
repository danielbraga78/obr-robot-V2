//! T9/1D: janelas sintéticas históricas, não as 25 geometrias nem fotos da pista.
//! Um gate vermelho é reprovação visual; Ambigua nunca conta como sucesso.

#[path = "support/metricas.rs"]
mod metricas;
#[path = "fixtures/vision_2b.rs"]
mod vision_2b;

use metricas::{StatusEnsaio, avaliar_visao};
use obr_robot::vision::geometria::ConfigGeometria;
use obr_robot::vision::observacao::{DominioGeometria, Payload, quantizar_erro};
use obr_robot::vision::pipeline::observar;
use obr_robot::vision::preparacao::{ConfigPreparacao, Roi, preparar};
use obr_robot::vision::quadro::{Envelope, EpocaFonte, Formato, Orientacao, QuadroEntrada};
use obr_robot::vision::segmentacao::{ConfigSegmentacao, ModoSegmentacao};
use vision_2b::{Amostra, Caso};

// IDs e índices congelados antes da execução; C2 inclui ambos os lados.
const IDS: [&str; 18] = [
    "c1-normal",
    "c1-sombra",
    "c1-baixo-contraste",
    "c2-esquerda-normal",
    "c2-esquerda-sombra",
    "c2-esquerda-baixo-contraste",
    "c2-direita-normal",
    "c2-direita-sombra",
    "c2-direita-baixo-contraste",
    "c3-normal",
    "c3-sombra",
    "c3-baixo-contraste",
    "c4-normal",
    "c4-sombra",
    "c4-baixo-contraste",
    "c5a-normal",
    "c5a-sombra",
    "c5a-baixo-contraste",
];
const DOMINIO: DominioGeometria = DominioGeometria {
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
const PREPARACAO: ConfigPreparacao = ConfigPreparacao {
    roi: Some(DOMINIO.roi),
    y_ref: Some(DOMINIO.y_ref),
};
// Perfil já exercitado em geometria_desktop.rs; não ajustado por ID/resultado.
const SEGMENTACAO: ConfigSegmentacao = ConfigSegmentacao {
    modo: ModoSegmentacao::Local {
        raio: 12,
        vizinhanca: 4,
        contraste_min: 20.0,
    },
    fundo_min_ausencia: 140,
};
const GEOMETRIA: ConfigGeometria = ConfigGeometria {
    largura_min: 3,
    largura_max: 15,
    y_inicio: 350,
    y_fim: 450,
    suporte_min: 10,
    deslocamento_max: 3,
    limiar_confianca: 0.5,
};

fn sequencia(id: &str) -> &'static vision_2b::Sequencia {
    vision_2b::catalogo()
        .iter()
        .find(|seq| seq.id == id)
        .expect("ID fixo deve existir no catálogo")
}

fn janela(id: &str) -> Vec<Amostra> {
    (0..20)
        .map(|indice| vision_2b::gerar(sequencia(id), indice).expect("receita histórica"))
        .collect()
}

fn entrada(amostra: &Amostra) -> QuadroEntrada<'_> {
    let quadro = &amostra.quadro;
    QuadroEntrada {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(quadro.envelope.epoca_fonte),
            timestamp_captura_us: quadro.envelope.timestamp_captura_us,
        },
        formato: match quadro.formato {
            vision_2b::Formato::Gray8 => Formato::Gray8,
            vision_2b::Formato::Rgb24 => Formato::Rgb24,
            vision_2b::Formato::Yuv420 => Formato::Yuv420,
        },
        largura: quadro.largura,
        altura: quadro.altura,
        stride: quadro.stride,
        canais: quadro.canais,
        orientacao: match quadro.orientacao {
            vision_2b::Orientacao::Normal => Orientacao::Normal,
            vision_2b::Orientacao::Rot180 => Orientacao::Rot180,
            vision_2b::Orientacao::FlipH => Orientacao::FlipH,
            vision_2b::Orientacao::FlipV => Orientacao::FlipV,
        },
        dados: &quadro.dados,
    }
}

// Geometria analítica da receita em y=400, independente de observar/estimar.
fn verdade(caso: Caso, indice: u32) -> u32 {
    match caso {
        Caso::C1 | Caso::C5A => 320,
        Caso::C2Esquerda => 280,
        Caso::C2Direita => 360,
        Caso::C3 => 278 + indice % 5,
        Caso::C4 => 361 - indice % 5, // espelho no quadro completo: 639 - x
        _ => panic!("caso fora do gate C1–C4/C5A"),
    }
}

fn validar_montagem(id: &str, amostras: &[Amostra]) -> Result<(), String> {
    let seq = sequencia(id);
    if amostras.len() != 20 {
        return Err("causa=comprimento_incorreto".to_owned());
    }
    for (i, amostra) in amostras.iter().enumerate() {
        let quadro = &amostra.quadro;
        let x = verdade(seq.caso, i as u32);
        let erro =
            |causa: &str| format!("posicao={i} indice_real={} causa={causa}", amostra.indice);
        if amostra.indice != i as u32 {
            return Err(erro(&format!("indice_incorreto esperado={i}")));
        }
        // Mesmas condições anteriores; agora cada uma identifica a causa.
        for (condicao, causa) in [
            (quadro.largura == 640, "largura_incorreta esperado=640"),
            (quadro.altura == 480, "altura_incorreta esperado=480"),
            (quadro.stride == 648, "stride_incorreto esperado=648"),
            (quadro.canais == 1, "canais_incorretos esperado=1"),
            (
                quadro.formato == vision_2b::Formato::Gray8,
                "formato_incorreto esperado=Gray8",
            ),
            (
                quadro.orientacao == vision_2b::Orientacao::Normal,
                "orientacao_incorreta esperado=Normal",
            ),
            (
                quadro.envelope.epoca_fonte == seq.epoca_fonte,
                "epoca_divergente_do_catalogo",
            ),
            (
                quadro.envelope.timestamp_captura_us == 1_000_000 + i as u64 * 33_333,
                "captura_divergente_da_cadencia",
            ),
            (
                Some(amostra.agora_us) == quadro.envelope.timestamp_captura_us.checked_add(10_000),
                "entrega_divergente_do_deslocamento",
            ),
            (
                amostra.perfil.roi
                    == (vision_2b::Roi {
                        x0: 100,
                        y0: 200,
                        largura: 440,
                        altura: 280,
                    }),
                "roi_divergente_do_perfil",
            ),
            (amostra.perfil.y_ref == 400, "y_ref_incorreto esperado=400"),
            (
                amostra.perfil.limiar_confianca == 0.5,
                "limiar_confianca_incorreto esperado=0.5",
            ),
            (
                amostra.verdade
                    == Some(vision_2b::Verdade {
                        x_verdade: x,
                        deslocamento_d: i64::from(x) - 320,
                    }),
                "verdade_divergente_da_geometria_analitica",
            ),
        ] {
            if !condicao {
                return Err(erro(causa));
            }
        }
        if let Err(motivo) = preparar(entrada(amostra), PREPARACAO) {
            return Err(erro(&format!("preparacao_invalida motivo={motivo:?}")));
        }
        // Linha utilizável em y_ref: nove pixels e ambos os flancos.
        // Só acessar o buffer após validar layout, nunca consultar o detector.
        let linha = &quadro.dados[400 * 648..401 * 648];
        let centro = x as usize;
        let interior = linha[centro];
        if !linha[centro - 4..=centro + 4]
            .iter()
            .all(|&pixel| pixel == interior)
        {
            return Err(erro("interior_da_linha_inconsistente_em_y_ref"));
        }
        if linha[centro - 5] <= interior || linha[centro + 5] <= interior {
            return Err(erro("flancos_sem_contraste_em_y_ref"));
        }
    }
    Ok(())
}

fn diagnostico_invalido(id: &str, amostras: &[Amostra]) -> Option<String> {
    validar_montagem(id, amostras).err().map(|causa| {
        let indices: Vec<_> = amostras.iter().map(|amostra| amostra.indice).collect();
        // Responsabilidade de manutenção do ensaio, não culpa atribuída ao detector.
        // Apenas metadados sintéticos: não imprimir buffers nem dados externos.
        format!(
            "JANELA id={id} comprimento={} esperado=20 indices_reais={indices:?} \
             status=Invalido responsavel=mantenedor_da_fixture/montagem \
             arquivo=tests/metricas_janelas_desktop.rs {causa}",
            amostras.len()
        )
    })
}

fn avaliar_janela(id: &str, amostras: &[Amostra]) -> StatusEnsaio {
    // Toda a montagem é validada antes da primeira chamada ao detector.
    if let Some(diagnostico) = diagnostico_invalido(id, amostras) {
        println!("{diagnostico}");
        return StatusEnsaio::Invalido;
    }
    let verdades: Vec<_> = (0..20).map(|i| verdade(sequencia(id).caso, i)).collect();
    let resultados: Vec<_> = amostras
        .iter()
        .zip(&verdades)
        .map(|(amostra, &x)| {
            let observacao = observar(entrada(amostra), PREPARACAO, &SEGMENTACAO, &GEOMETRIA);
            assert_eq!(observacao.envelope, entrada(amostra).envelope);
            let erro = match observacao.payload {
                Payload::Valida(linha) => quantizar_erro(linha.x_centroide, 640)
                    .ok()
                    .map(|(detectado, _)| i64::from(detectado) - i64::from(x)),
                _ => None,
            };
            println!(
                "QUADRO id={id} indice={} captura_us={} entrega_simulada_us={} verdade={x} d={} e_vis={erro:?} payload={:?}",
                amostra.indice,
                observacao.envelope.timestamp_captura_us,
                amostra.agora_us,
                i64::from(x) - 320,
                observacao.payload
            );
            Some(observacao)
        })
        .collect();
    let status = avaliar_visao(&resultados, &verdades, DOMINIO, 0.5);
    println!("JANELA id={id} indices=0..20 denominador=20 status={status:?}");
    status
}

#[test]
fn diagnostico_lote_truncado_registra_comprimento_e_indices_reais() {
    let amostras = janela("c1-normal");
    let diagnostico = diagnostico_invalido("c1-normal", &amostras[..19])
        .expect("lote truncado deve ter diagnóstico");
    assert!(diagnostico.contains("comprimento=19 esperado=20"));
    assert!(diagnostico.contains(
        "indices_reais=[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18]"
    ));
    assert!(diagnostico.contains("causa=comprimento_incorreto"));
    assert!(diagnostico.contains("responsavel=mantenedor_da_fixture/montagem"));
    assert!(!diagnostico.contains("indices=0..20"));
    assert_eq!(
        avaliar_janela("c1-normal", &amostras[..19]),
        StatusEnsaio::Invalido
    );
}

#[test]
fn diagnostico_indice_incorreto_localiza_posicao_e_causa() {
    let mut amostras = janela("c1-normal");
    amostras[7].indice = 99;
    let diagnostico = diagnostico_invalido("c1-normal", &amostras)
        .expect("índice incorreto deve ter diagnóstico");
    assert!(diagnostico.contains("posicao=7 indice_real=99"));
    assert!(diagnostico.contains("causa=indice_incorreto esperado=7"));
    assert!(diagnostico.contains("comprimento=20 esperado=20"));
    assert!(diagnostico.contains("responsavel=mantenedor_da_fixture/montagem"));
    assert_eq!(
        avaliar_janela("c1-normal", &amostras),
        StatusEnsaio::Invalido
    );
}

#[test]
fn janelas_fixas_c1_c4_c5a_gate_visual_1d() {
    println!(
        "ENSAIO sintetico GRAY8 640x480 stride=648 canais=1 orientacao=Normal \
         cadencia_us=33333 captura_base_us=1000000 entrega_simulada=captura+10000 \
         coordenadas=quadro_canonico_global x_eixo=320 sem_controle_sem_benchmark \
         dominio={DOMINIO:?} segmentacao={SEGMENTACAO:?} geometria={GEOMETRIA:?}"
    );
    // Fixar inclusive os buffers e as verdades antes de observar qualquer resultado.
    let janelas: Vec<_> = IDS.iter().map(|&id| (id, janela(id))).collect();
    let mut nao_aprovadas = Vec::new();
    for (id, amostras) in &janelas {
        let status = avaliar_janela(id, amostras);
        if status != StatusEnsaio::Aprovado {
            nao_aprovadas.push((*id, status));
        }
    }
    // Asserção somente após registrar TODAS as janelas, sem fail-fast por quadro.
    assert!(
        nao_aprovadas.is_empty(),
        "gate visual 1D NÃO aprovado: {nao_aprovadas:?}"
    );
}

#[test]
fn fixture_invalida_nao_se_confunde_com_falha_visual() {
    let mut amostras = janela("c1-normal");
    amostras[7].quadro.dados.pop();
    let diagnostico =
        diagnostico_invalido("c1-normal", &amostras).expect("buffer truncado deve ter diagnóstico");
    assert!(diagnostico.contains("posicao=7 indice_real=7"));
    assert!(diagnostico.contains("causa=preparacao_invalida motivo="));
    assert_eq!(
        avaliar_janela("c1-normal", &amostras),
        StatusEnsaio::Invalido
    );
    // O pipeline deve preservar sua própria distinção: quadro inválido -> Invalida.
    let observacao = observar(entrada(&amostras[7]), PREPARACAO, &SEGMENTACAO, &GEOMETRIA);
    assert!(matches!(observacao.payload, Payload::Invalida { .. }));
    let mut verdades = vec![320; 20];
    let resultados = vec![Some(observacao); 20];
    // Se a montagem fosse válida, uma saída Invalida seria falha do detector.
    assert_eq!(
        avaliar_visao(&resultados, &verdades, DOMINIO, 0.5),
        StatusEnsaio::Reprovado
    );
    verdades[7] = 640;
    assert_eq!(
        avaliar_visao(&resultados, &verdades, DOMINIO, 0.5),
        StatusEnsaio::Invalido
    );
    assert_eq!(
        avaliar_janela("c1-normal", &amostras[..19]),
        StatusEnsaio::Invalido
    );
}
