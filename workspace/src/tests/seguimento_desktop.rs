use obr_robot::control::fila::FilaObservacoes;
use obr_robot::control::seguimento::{AcaoLogica, PerfilSeguimento, Seguidor};
use obr_robot::control::temporal::{
    AutorizacaoSimulada, ContextoEvento, ControladorTemporal, EventoLacuna, PerfilTemporal,
    Permissao,
};
use obr_robot::vision::observacao::{DominioGeometria, LinhaValida, Payload};
use obr_robot::vision::preparacao::Roi;
use obr_robot::vision::quadro::{Envelope, EpocaFonte};

fn perfil_temporal() -> PerfilTemporal {
    PerfilTemporal {
        dominio: DominioGeometria {
            largura: 640,
            altura: 480,
            roi: Roi {
                x0: 0,
                y0: 0,
                largura: 640,
                altura: 480,
            },
            y_ref: 400,
        },
        limiar_confianca: 0.5,
        idade_maxima_us: 200_000,
    }
}

fn perfil_seguimento() -> PerfilSeguimento {
    PerfilSeguimento {
        k_erro: 0.01,
        k_angulo: 0.005,
        wz_max: 1.0,
        vx_nominal: 0.5,
        vx_min: 0.0,
        vx_max: 0.5,
        vx_sem_angulo: 0.2,
        vx_lacuna: 0.1,
        variacao_vx_por_s: 100.0,
    }
}

fn contexto(agora_us: u64) -> ContextoEvento {
    ContextoEvento {
        agora_us,
        ativar_fonte: None,
        link_operacional: true,
        autorizacao: AutorizacaoSimulada::Revogada,
        parada_tratada: None,
        falha_local: false,
        configuracao_seguimento_valida: true,
        lacuna: EventoLacuna::Nenhum,
    }
}

fn linha(erro_lateral: i64, confianca: f64, angulo_graus: Option<f64>) -> LinhaValida {
    LinhaValida {
        x_centroide: (320_i64 + erro_lateral) as f64,
        y_ref: 400,
        erro_lateral,
        confianca,
        angulo_graus,
    }
}

fn permissao_apta<'a>(
    controlador: &'a mut ControladorTemporal,
    fila: &mut FilaObservacoes,
    linha: LinhaValida,
) -> Permissao<'a> {
    permissao_apta_no_instante(controlador, fila, linha, 2_000, false)
}

fn permissao_apta_com_lacuna<'a>(
    controlador: &'a mut ControladorTemporal,
    fila: &mut FilaObservacoes,
    linha: LinhaValida,
    inicio_lacuna: bool,
) -> Permissao<'a> {
    permissao_apta_no_instante(controlador, fila, linha, 2_000, inicio_lacuna)
}

fn permissao_apta_no_instante<'a>(
    controlador: &'a mut ControladorTemporal,
    fila: &mut FilaObservacoes,
    linha: LinhaValida,
    agora_us: u64,
    inicio_lacuna: bool,
) -> Permissao<'a> {
    let epoca = EpocaFonte(17);
    let instante_ativacao = agora_us - 1_000;
    let mut ativacao = contexto(instante_ativacao);
    ativacao.ativar_fonte = Some(epoca);
    let parada_id = {
        let primeira = controlador.evento(ativacao, fila);
        primeira
            .permissao
            .parada_id()
            .expect("a ativação inicial deve produzir STOP")
    };
    permissao_apta_posterior(
        controlador,
        fila,
        linha,
        agora_us,
        agora_us - 500,
        parada_id,
        inicio_lacuna,
    )
}

fn permissao_apta_posterior<'a>(
    controlador: &'a mut ControladorTemporal,
    fila: &mut FilaObservacoes,
    linha: LinhaValida,
    agora_us: u64,
    captura_us: u64,
    parada_id: u64,
    inicio_lacuna: bool,
) -> Permissao<'a> {
    fila.publicar(obr_robot::control::fila::EntradaObservacao {
        envelope: Some(Envelope {
            epoca_fonte: EpocaFonte(17),
            timestamp_captura_us: captura_us,
        }),
        dominio_comparavel: true,
        payload: Payload::Valida(linha),
    })
    .expect("a fila de teste tem capacidade");

    let mut evento = contexto(agora_us);
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id };
    evento.parada_tratada = Some(parada_id);
    if inicio_lacuna {
        evento.lacuna = EventoLacuna::Inicio;
    }
    let resultado = controlador.evento(evento, fila);
    assert!(resultado.permissao.ativa().is_some());
    assert_eq!(resultado.permissao.evento_us(), agora_us);
    resultado.permissao
}

fn permissao_stop<'a>(controlador: &'a mut ControladorTemporal, agora_us: u64) -> Permissao<'a> {
    let mut fila = FilaObservacoes::nova(1);
    controlador.evento(contexto(agora_us), &mut fila).permissao
}

fn permissao_bloqueada<'a>(controlador: &'a mut ControladorTemporal) -> Permissao<'a> {
    let mut fila = FilaObservacoes::nova(1);
    let mut ativacao = contexto(1_000);
    ativacao.ativar_fonte = Some(EpocaFonte(23));
    {
        let _primeira = controlador.evento(ativacao, &mut fila);
    }
    let mut epoca_reutilizada = contexto(2_000);
    epoca_reutilizada.ativar_fonte = Some(EpocaFonte(23));
    controlador.evento(epoca_reutilizada, &mut fila).permissao
}

fn acao(linha: LinhaValida, perfil: Option<PerfilSeguimento>) -> AcaoLogica {
    let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila = FilaObservacoes::nova(1);
    let permissao = permissao_apta(&mut controlador, &mut fila, linha);
    let mut seguidor = Seguidor::novo(perfil);
    seguidor.decidir(2_000, &permissao)
}

fn wz(acao: AcaoLogica) -> f64 {
    match acao {
        AcaoLogica::Movimento(comando) => comando.wz,
        outra => panic!("esperado Movimento, recebido {outra:?}"),
    }
}

fn vx_apos_rampa(linha: LinhaValida, perfil: PerfilSeguimento) -> f64 {
    let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila = FilaObservacoes::nova(1);
    let mut seguidor = Seguidor::novo(Some(perfil));
    {
        let permissao = permissao_apta(&mut controlador, &mut fila, linha);
        seguidor.decidir(2_000, &permissao);
    }
    let permissao = permissao_apta_posterior(
        &mut controlador,
        &mut fila,
        linha,
        102_000,
        101_500,
        1,
        false,
    );
    vx(seguidor.decidir(102_000, &permissao)).1
}

fn vx(acao: AcaoLogica) -> (u64, f64) {
    match acao {
        AcaoLogica::Movimento(comando) => (comando.id, comando.vx),
        outra => panic!("esperado Movimento, recebido {outra:?}"),
    }
}

#[test]
fn permissao_retida_nao_move_apos_o_instante_do_evento() {
    let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila = FilaObservacoes::nova(1);
    let permissao = permissao_apta(&mut controlador, &mut fila, linha(0, 1.0, Some(0.0)));
    let mut seguidor = Seguidor::novo(Some(perfil_seguimento()));

    assert!(matches!(
        seguidor.decidir(1_002_000, &permissao),
        AcaoLogica::Bloqueada
    ));
}

#[test]
fn permissao_apta_e_de_uso_unico_mesmo_no_mesmo_instante() {
    let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila = FilaObservacoes::nova(1);
    let permissao = permissao_apta(&mut controlador, &mut fila, linha(0, 1.0, Some(0.0)));
    let mut seguidor = Seguidor::novo(Some(perfil_seguimento()));

    assert!(matches!(
        seguidor.decidir(2_000, &permissao),
        AcaoLogica::Movimento(_)
    ));
    assert!(matches!(
        seguidor.decidir(2_000, &permissao),
        AcaoLogica::Bloqueada
    ));
}

#[test]
fn direita_positiva_soma_sinais_e_satura() {
    let mut perfil = perfil_seguimento();
    perfil.k_angulo = 0.0;
    assert!((wz(acao(linha(40, 1.0, None), Some(perfil))) - 0.4).abs() < 1e-12);
    assert!((wz(acao(linha(-40, 1.0, None), Some(perfil))) - (-0.4)).abs() < 1e-12);
    assert!((wz(acao(linha(200, 1.0, None), Some(perfil))) - 1.0).abs() < 1e-12);
    assert!((wz(acao(linha(-200, 1.0, None), Some(perfil))) - (-1.0)).abs() < 1e-12);

    perfil.k_erro = 0.0;
    perfil.k_angulo = 0.005;
    assert!((wz(acao(linha(0, 1.0, Some(45.0)), Some(perfil))) - 0.225).abs() < 1e-12);
    assert!((wz(acao(linha(0, 1.0, Some(-45.0)), Some(perfil))) - (-0.225)).abs() < 1e-12);

    perfil.k_erro = 0.01;
    perfil.k_angulo = 0.005;
    assert!((wz(acao(linha(40, 1.0, Some(-20.0)), Some(perfil))) - 0.3).abs() < 1e-12);
}

#[test]
fn angulo_ausente_nao_reusa_valor_anterior_e_limita_avanco() {
    let mut perfil = perfil_seguimento();
    perfil.vx_sem_angulo = 0.2;
    let mut seguidor = Seguidor::novo(Some(perfil));
    let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila = FilaObservacoes::nova(1);
    {
        let primeira = permissao_apta(&mut controlador, &mut fila, linha(0, 1.0, Some(20.0)));
        seguidor.decidir(2_000, &primeira);
    }
    let curva = permissao_apta_posterior(
        &mut controlador,
        &mut fila,
        linha(0, 1.0, Some(20.0)),
        102_000,
        101_500,
        1,
        false,
    );
    let curva = seguidor.decidir(102_000, &curva);
    assert!((vx(curva).1 - (0.5 / 1.1)).abs() < 1e-12);

    let sem_angulo = permissao_apta_posterior(
        &mut controlador,
        &mut fila,
        linha(40, 1.0, None),
        202_000,
        201_500,
        1,
        false,
    );
    let sem_curva = seguidor.decidir(202_000, &sem_angulo);
    match sem_curva {
        AcaoLogica::Movimento(comando) => {
            assert!((comando.wz - 0.4).abs() < 1e-12);
            assert!((comando.vx - 0.2).abs() < 1e-12);
        }
        outra => panic!("esperado Movimento, recebido {outra:?}"),
    }

    perfil.vx_sem_angulo = 0.5;
    let baixo = vx_apos_rampa(linha(0, 0.5, None), perfil);
    let alto = vx_apos_rampa(linha(0, 1.0, None), perfil);
    assert!(baixo <= alto, "confiança menor não pode aumentar avanço");
    let reta = vx_apos_rampa(linha(0, 1.0, Some(0.0)), perfil);
    let curva = vx_apos_rampa(linha(0, 1.0, Some(45.0)), perfil);
    assert!(curva < reta, "curva maior reduz avanço no alvo calculado");
}

#[test]
fn stop_prevalece_sobre_rampa_e_minimo_e_reinicia_suavizacao() {
    let mut perfil = perfil_seguimento();
    perfil.vx_min = 0.1;
    perfil.vx_sem_angulo = 0.5;
    perfil.vx_lacuna = 0.5;
    perfil.variacao_vx_por_s = 2.0;
    let mut seguidor = Seguidor::novo(Some(perfil));

    let id_anterior = {
        let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
        let mut fila = FilaObservacoes::nova(1);
        {
            let apta = permissao_apta(&mut controlador, &mut fila, linha(0, 1.0, Some(0.0)));
            let primeiro = seguidor.decidir(2_000, &apta);
            assert_eq!(vx(primeiro).1, 0.0, "a rampa começa do repouso");
        }
        let apta = permissao_apta_posterior(
            &mut controlador,
            &mut fila,
            linha(0, 1.0, Some(0.0)),
            102_000,
            101_500,
            1,
            false,
        );
        let acelerado = seguidor.decidir(102_000, &apta);
        assert!((vx(acelerado).1 - 0.2).abs() < 1e-12);
        vx(acelerado).0
    };

    {
        let mut controlador_stop = ControladorTemporal::novo(Some(perfil_temporal()));
        let stop = permissao_stop(&mut controlador_stop, 202_000);
        let acao_stop = seguidor.decidir(202_000, &stop);
        assert!(matches!(acao_stop, AcaoLogica::Stop { .. }));
        assert_eq!(stop.parada_id(), Some(1));
    }

    let mut controlador_novo = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila_nova = FilaObservacoes::nova(1);
    let apta_nova = permissao_apta_no_instante(
        &mut controlador_novo,
        &mut fila_nova,
        linha(0, 1.0, Some(0.0)),
        302_000,
        false,
    );
    let apos_stop = seguidor.decidir(302_000, &apta_nova);
    let (id_novo, vx_novo) = vx(apos_stop);
    assert_ne!(id_novo, id_anterior, "cada decisão gera ID próprio");
    assert_eq!(
        vx_novo, 0.0,
        "STOP zera memória e a retomada parte do repouso"
    );
}

#[test]
fn confianca_e_lacuna_nao_podem_exceder_tetos() {
    let mut perfil = perfil_seguimento();
    perfil.vx_min = 0.0;
    perfil.vx_sem_angulo = 0.5;
    perfil.vx_lacuna = 0.1;
    let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila = FilaObservacoes::nova(1);
    let mut seguidor = Seguidor::novo(Some(perfil));
    {
        let permissao = permissao_apta(&mut controlador, &mut fila, linha(0, 1.0, None));
        seguidor.decidir(2_000, &permissao);
    }
    let permissao = permissao_apta_posterior(
        &mut controlador,
        &mut fila,
        linha(0, 1.0, None),
        102_000,
        101_500,
        1,
        false,
    );
    let normal = seguidor.decidir(102_000, &permissao);
    assert!((vx(normal).1 - 0.5).abs() < 1e-12);

    let mut controlador_lacuna = ControladorTemporal::novo(Some(perfil_temporal()));
    let mut fila_lacuna = FilaObservacoes::nova(1);
    let mut seguidor_lacuna = Seguidor::novo(Some(perfil));
    {
        let permissao_lacuna = permissao_apta_com_lacuna(
            &mut controlador_lacuna,
            &mut fila_lacuna,
            linha(0, 1.0, None),
            true,
        );
        assert!(permissao_lacuna.lacuna_reduzida());
        seguidor_lacuna.decidir(2_000, &permissao_lacuna);
    }
    let permissao_lacuna = permissao_apta_posterior(
        &mut controlador_lacuna,
        &mut fila_lacuna,
        linha(0, 1.0, None),
        52_000,
        51_500,
        1,
        false,
    );
    assert!(permissao_lacuna.lacuna_reduzida());
    let reduzida = seguidor_lacuna.decidir(52_000, &permissao_lacuna);
    assert!((vx(reduzida).1 - 0.1).abs() < 1e-12);
}

#[test]
fn perfil_invalido_bloqueia_em_vez_de_ser_corrigido_por_clamp() {
    let mut perfil = perfil_seguimento();
    perfil.k_erro = f64::NAN;
    assert!(matches!(
        acao(linha(40, 1.0, None), Some(perfil)),
        AcaoLogica::Bloqueada
    ));

    let mut perfil = perfil_seguimento();
    perfil.k_angulo = f64::INFINITY;
    assert!(matches!(
        acao(linha(0, 1.0, Some(0.0)), Some(perfil)),
        AcaoLogica::Bloqueada
    ));

    let mut perfil = perfil_seguimento();
    perfil.vx_min = -0.1;
    assert!(matches!(
        acao(linha(0, 1.0, Some(0.0)), Some(perfil)),
        AcaoLogica::Bloqueada
    ));

    let mut perfil = perfil_seguimento();
    perfil.vx_max = 1.01;
    assert!(matches!(
        acao(linha(0, 1.0, Some(0.0)), Some(perfil)),
        AcaoLogica::Bloqueada
    ));

    let mut perfil = perfil_seguimento();
    perfil.wz_max = 1.01;
    assert!(matches!(
        acao(linha(0, 1.0, Some(0.0)), Some(perfil)),
        AcaoLogica::Bloqueada
    ));

    let mut perfil = perfil_seguimento();
    perfil.vx_min = 0.3;
    perfil.vx_sem_angulo = 0.2;
    assert!(matches!(
        acao(linha(0, 1.0, Some(0.0)), Some(perfil)),
        AcaoLogica::Bloqueada
    ));
    assert!(matches!(
        acao(linha(0, 1.0, Some(0.0)), None),
        AcaoLogica::Bloqueada
    ));

    let mut controlador = ControladorTemporal::novo(Some(perfil_temporal()));
    let bloqueada = permissao_bloqueada(&mut controlador);
    let mut seguidor = Seguidor::novo(Some(perfil_seguimento()));
    assert!(bloqueada.is_bloqueada());
    assert!(matches!(
        seguidor.decidir(2_000, &bloqueada),
        AcaoLogica::Bloqueada
    ));

    let mut perfil_overflow = perfil_seguimento();
    perfil_overflow.k_erro = f64::MAX;
    assert!(matches!(
        acao(linha(40, 1.0, None), Some(perfil_overflow)),
        AcaoLogica::Bloqueada
    ));
}
