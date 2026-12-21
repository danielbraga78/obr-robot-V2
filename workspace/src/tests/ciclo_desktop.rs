//! T9/1D: medição opt-in de computação desktop, não de movimento físico.
//! A execução requer autorização específica e metadados OBR_BENCH_* do validador.

#[path = "support/metricas.rs"]
mod metricas;
#[allow(
    dead_code,
    reason = "somente composição nominal do suporte T8 neste ensaio"
)]
#[path = "support/simulacao.rs"]
mod simulacao;
#[path = "fixtures/vision_2b.rs"]
mod vision_2b;

use std::time::{Duration, Instant};

use metricas::{StatusEnsaio, avaliar_ciclos, avaliar_visao};
use obr_robot::control::seguimento::{AcaoLogica, PerfilSeguimento};
use obr_robot::control::temporal::{
    AutorizacaoSimulada, ContextoEvento, EventoLacuna, PerfilTemporal,
};
use obr_robot::vision::geometria::ConfigGeometria;
use obr_robot::vision::observacao::{DominioGeometria, Payload};
use obr_robot::vision::pipeline::observar;
use obr_robot::vision::preparacao::{ConfigPreparacao, Roi};
use obr_robot::vision::quadro::{Envelope, EpocaFonte, Formato, Orientacao, QuadroEntrada};
use obr_robot::vision::segmentacao::{ConfigSegmentacao, ModoSegmentacao};

const N: usize = 200;
// Reservada para esta instância isolada; não é época de dispositivo/runtime.
const EPOCA: EpocaFonte = EpocaFonte(9_000_009);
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
// Parâmetros iniciais do plano, seção 4; sem ajuste pelo resultado.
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
const TEMPORAL: PerfilTemporal = PerfilTemporal {
    dominio: DOMINIO,
    limiar_confianca: 0.5,
    idade_maxima_us: 200_000,
};
const SEGUIMENTO: PerfilSeguimento = PerfilSeguimento {
    k_erro: 0.01,
    k_angulo: 0.005,
    wz_max: 1.0,
    vx_nominal: 0.5,
    vx_min: 0.0,
    vx_max: 0.5,
    vx_sem_angulo: 0.2,
    vx_lacuna: 0.1,
    variacao_vx_por_s: 2.0,
};

fn entrada(amostra: &vision_2b::Amostra) -> QuadroEntrada<'_> {
    let quadro = &amostra.quadro;
    QuadroEntrada {
        envelope: Envelope {
            epoca_fonte: EpocaFonte(quadro.envelope.epoca_fonte),
            timestamp_captura_us: quadro.envelope.timestamp_captura_us,
        },
        formato: Formato::Gray8,
        largura: quadro.largura,
        altura: quadro.altura,
        stride: quadro.stride,
        canais: quadro.canais,
        orientacao: Orientacao::Normal,
        dados: &quadro.dados,
    }
}

fn contexto(agora_us: u64, parada_id: u64, tratada: bool) -> ContextoEvento {
    ContextoEvento {
        agora_us,
        ativar_fonte: None,
        link_operacional: true,
        autorizacao: AutorizacaoSimulada::Concedida { parada_id },
        parada_tratada: tratada.then_some(parada_id),
        falha_local: false,
        configuracao_seguimento_valida: true,
        lacuna: EventoLacuna::Nenhum,
    }
}

#[test]
#[ignore = "medicao explicita de 200 ciclos no desktop"]
fn duzentos_ciclos_reais() {
    // Não consultar comandos externos, rede ou dispositivos. Quem autorizar a
    // rodada fornece valores reais, inclusive carga concorrente, antes de medir.
    for chave in [
        "OBR_BENCH_CPU",
        "OBR_BENCH_SO",
        "OBR_BENCH_TOOLCHAIN",
        "OBR_BENCH_REVISAO",
        "OBR_BENCH_PERFIL_BUILD",
        "OBR_BENCH_CARGA_CONCORRENTE",
    ] {
        let valor = std::env::var(chave)
            .unwrap_or_else(|_| panic!("metadado obrigatório do validador: {chave}"));
        assert!(!valor.trim().is_empty(), "metadado vazio: {chave}");
        println!("{chave}={valor}");
    }
    println!(
        "programa={} {}; alvo={}-{}; debug_assertions={}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        cfg!(debug_assertions)
    );
    println!(
        "fixture=c1-normal; indices=i%20; N={N}; epoca={EPOCA:?}; \
         captura_us=1000000+i*33333; agora_us=captura+10000; x_verdade=320; \
         formato=GRAY8; orientacao=Normal; dimensoes=640x480; stride=648; canais=1"
    );
    println!(
        "preparacao={PREPARACAO:?}; segmentacao={SEGMENTACAO:?}; geometria={GEOMETRIA:?}; \
         temporal={TEMPORAL:?}; seguimento={SEGUIMENTO:?}; capacidade_fila=256"
    );
    println!(
        "aquecimento: nenhum ciclo previo de percepcao; geracao/validacao dos 200 buffers \
         e ativacao logica inicial fora da medicao; sem descarte de amostras. \
         Carga: sequencial, sem espera pela cadencia logica, sem threads criadas pelo ensaio. \
         Coleta somente em memoria; sem codec, ACK, rodas ou t_zero."
    );

    let seq = vision_2b::catalogo()
        .iter()
        .find(|seq| seq.id == "c1-normal")
        .expect("ID congelado no catálogo");
    assert_eq!(seq.caso, vision_2b::Caso::C1);
    assert_eq!(seq.luz, vision_2b::Luz::Normal);
    assert!(
        vision_2b::catalogo()
            .iter()
            .all(|seq| seq.epoca_fonte != EPOCA.0)
    );
    let amostras: Vec<_> = (0..N)
        .map(|i| {
            let mut amostra = vision_2b::gerar(seq, (i % 20) as u32).expect("fixture C1");
            let quadro = &mut amostra.quadro;
            assert_eq!(quadro.formato, vision_2b::Formato::Gray8);
            assert_eq!(quadro.orientacao, vision_2b::Orientacao::Normal);
            assert_eq!(
                (quadro.largura, quadro.altura, quadro.stride),
                (640, 480, 648)
            );
            assert_eq!(quadro.canais, 1);
            assert_eq!(quadro.dados.len(), 648 * 480);
            assert_eq!(amostra.indice, (i % 20) as u32);
            assert_eq!(
                amostra.verdade,
                Some(vision_2b::Verdade {
                    x_verdade: 320,
                    deslocamento_d: 0,
                })
            );
            assert_eq!(amostra.perfil.y_ref, DOMINIO.y_ref);
            // Verdade independente da saída do detector: reta centrada x=320,
            // largura 9, em todo quadro canônico; padding nunca é imagem.
            for linha in quadro.dados.as_chunks::<648>().0 {
                for (x, &pixel) in linha[..640].iter().enumerate() {
                    assert_eq!(pixel, if (316..=324).contains(&x) { 20 } else { 220 });
                }
                assert!(linha[640..].iter().all(|&pixel| pixel == 0xA5));
            }
            quadro.envelope.epoca_fonte = EPOCA.0;
            quadro.envelope.timestamp_captura_us = 1_000_000 + i as u64 * 33_333;
            amostra.agora_us = quadro.envelope.timestamp_captura_us + 10_000;
            amostra
        })
        .collect();

    let mut simulacao = simulacao::Simulacao::nova(Some(TEMPORAL), Some(SEGUIMENTO), 256);
    let mut ativacao = contexto(999_999, 1, false);
    ativacao.ativar_fonte = Some(EPOCA);
    let inicial = simulacao.evento(ativacao);
    assert!(matches!(inicial, AcaoLogica::Stop { .. }));
    let mut parada_id = simulacao
        .registros()
        .last()
        .expect("ativação")
        .estado
        .parada_id;
    let mut tratada = simulacao.registros().last().expect("ativação").entregue;
    let mut medicoes = Vec::with_capacity(N);
    let origem = Instant::now();

    for amostra in &amostras {
        let inicio = Instant::now();
        let observacao = observar(entrada(amostra), PREPARACAO, &SEGMENTACAO, &GEOMETRIA);
        let publicacao = simulacao.publicar(observacao);
        let acao = simulacao.evento(contexto(amostra.agora_us, parada_id, tratada));
        // evento já tentou coletar a ação em memória antes de retornar.
        let fim = Instant::now();
        let registro = *simulacao.registros().last().expect("registro de coleta");
        medicoes.push((inicio, fim, observacao, acao, registro, publicacao));
        parada_id = registro.estado.parada_id;
        tratada = registro.entregue && matches!(acao, AcaoLogica::Stop { .. });
    }

    let duracoes: Vec<_> = medicoes
        .iter()
        .map(|(a, b, ..)| b.duration_since(*a))
        .collect();
    for (i, (inicio, fim, observacao, acao, registro, publicacao)) in medicoes.iter().enumerate() {
        println!(
            "i={i}; indice={}; captura_us={}; agora_us={}; verdade_x=320; \
             inicio_rel_ns={}; fim_rel_ns={}; duracao_ns={}; publicacao={publicacao:?}; \
             observacao={observacao:?}; acao={acao:?}; coleta={registro:?}",
            i % 20,
            amostras[i].quadro.envelope.timestamp_captura_us,
            amostras[i].agora_us,
            inicio.duration_since(origem).as_nanos(),
            fim.duration_since(origem).as_nanos(),
            duracoes[i].as_nanos(),
        );
    }
    let status_ciclos = avaliar_ciclos(&duracoes);
    println!(
        "ciclos={}; max_ns={}; violacoes_50ms={}; status_ciclos={status_ciclos:?}",
        duracoes.len(),
        duracoes.iter().max().expect("200 durações").as_nanos(),
        duracoes
            .iter()
            .filter(|&&d| d > Duration::from_millis(50))
            .count(),
    );
    let ambiguas = medicoes
        .iter()
        .filter(|m| m.2.payload == Payload::Ambigua)
        .count();
    let stops = medicoes
        .iter()
        .filter(|m| matches!(m.3, AcaoLogica::Stop { .. }))
        .count();
    println!("observacoes_ambiguas={ambiguas}/{N}; acoes_stop={stops}/{N}");
    // Dez janelas fixas, sem substituir falhas nem aprovar visão pelo tempo.
    for (janela, lote) in medicoes.as_chunks::<20>().0.iter().enumerate() {
        let resultados: Vec<_> = lote.iter().map(|m| Some(m.2)).collect();
        println!(
            "janela_visual={janela}; indices=0..20; status_visao={:?}",
            avaliar_visao(&resultados, &[320; 20], DOMINIO, 0.5)
        );
    }
    println!(
        "Resultado temporal não aprova seguimento visual, matriz real, runtime ou hardware; \
         Ambigua/STOP são bloqueios conservadores, não êxito visual."
    );
    assert_eq!(medicoes.len(), N);
    for (i, medicao) in medicoes.iter().enumerate() {
        assert!(medicao.5.is_ok(), "publicação falhou no ciclo {i}");
        assert_eq!(medicao.2.envelope, entrada(&amostras[i]).envelope);
        assert_eq!(
            medicao.4.estado.marcador,
            Some(amostras[i].quadro.envelope.timestamp_captura_us)
        );
        assert!(medicao.4.entregue, "não houve coleta no ciclo {i}");
    }
    assert_eq!(
        status_ciclos,
        StatusEnsaio::Aprovado,
        "critério temporal 1D"
    );
}
