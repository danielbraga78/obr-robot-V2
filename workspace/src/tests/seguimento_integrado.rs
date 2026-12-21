mod support;

use obr_robot::control::fila::ErroFila;
use obr_robot::control::seguimento::{AcaoLogica, PerfilSeguimento};
use obr_robot::control::temporal::{
    AutorizacaoSimulada, ContextoEvento, EventoLacuna, PerfilTemporal,
};
use obr_robot::vision::observacao::{DominioGeometria, LinhaValida, Observacao, Payload};
use obr_robot::vision::preparacao::Roi;
use obr_robot::vision::quadro::{Envelope, EpocaFonte};
use support::simulacao::{EstadoFonteSimulada, Simulacao};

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

fn observacao(epoca: EpocaFonte, captura_us: u64, payload: Payload) -> Observacao {
    Observacao {
        envelope: Envelope {
            epoca_fonte: epoca,
            timestamp_captura_us: captura_us,
        },
        payload,
    }
}

fn linha(erro_lateral: i64, angulo_graus: Option<f64>) -> Payload {
    Payload::Valida(LinhaValida {
        x_centroide: (320_i64 + erro_lateral) as f64,
        y_ref: 400,
        erro_lateral,
        confianca: 1.0,
        angulo_graus,
    })
}

fn iniciar(epoca: EpocaFonte, capacidade: usize) -> Simulacao {
    let mut simulacao = Simulacao::nova(
        Some(perfil_temporal()),
        Some(perfil_seguimento()),
        capacidade,
    );
    let mut ativacao = contexto(0);
    ativacao.ativar_fonte = Some(epoca);
    assert!(matches!(
        simulacao.evento(ativacao),
        AcaoLogica::Stop { parada_id: 1 }
    ));
    simulacao
}

fn iniciar_em_movimento(epoca: EpocaFonte, capacidade: usize) -> Simulacao {
    let mut simulacao = iniciar(epoca, capacidade);
    movimento(retomar(
        &mut simulacao,
        epoca,
        500,
        1_000,
        linha(0, Some(0.0)),
    ));
    let comando = movimento(retomar(
        &mut simulacao,
        epoca,
        50_000,
        100_000,
        linha(0, Some(0.0)),
    ));
    assert!(comando.vx > 0.0);
    simulacao
}

fn parar_atual(simulacao: &Simulacao) -> u64 {
    simulacao
        .registros()
        .last()
        .expect("o evento deve ser registrado")
        .estado
        .parada_id
}

fn autorizar_parada(contexto: &mut ContextoEvento, parada_id: u64) {
    contexto.parada_tratada = Some(parada_id);
    contexto.autorizacao = AutorizacaoSimulada::Concedida { parada_id };
}

fn retomar(
    simulacao: &mut Simulacao,
    epoca: EpocaFonte,
    captura_us: u64,
    agora_us: u64,
    linha_payload: Payload,
) -> AcaoLogica {
    let parada_id = parar_atual(simulacao);
    simulacao
        .publicar(observacao(epoca, captura_us, linha_payload))
        .expect("a fila do cenário deve aceitar a observação sintética");
    let mut evento = contexto(agora_us);
    autorizar_parada(&mut evento, parada_id);
    simulacao.evento(evento)
}

fn movimento(acao: AcaoLogica) -> obr_robot::control::seguimento::Comando {
    match acao {
        AcaoLogica::Movimento(comando) => comando,
        outra => panic!("esperado Movimento, recebido {outra:?}"),
    }
}

#[test]
fn fifo_stop_absoluto_rejeita_replay_e_retomada_emite_comando_novo() {
    let epoca = EpocaFonte(41);
    let mut simulacao = iniciar(epoca, 8);
    let reta = movimento(retomar(
        &mut simulacao,
        epoca,
        500,
        1_000,
        linha(0, Some(0.0)),
    ));
    assert_eq!(reta.vx, 0.0, "a rampa começa do repouso");

    let curva_direita = movimento(retomar(
        &mut simulacao,
        epoca,
        50_000,
        100_000,
        linha(40, Some(20.0)),
    ));
    assert!((curva_direita.wz - 0.5).abs() < 1e-12);
    assert!(curva_direita.vx > 0.0);

    // Os dois itens entram antes do corte FIFO do evento de queda. A Valida
    // posterior avança M, mas não pode cancelar o STOP solicitado pela Ausente.
    simulacao
        .publicar(observacao(epoca, 105_000, Payload::Ausente))
        .unwrap();
    simulacao
        .publicar(observacao(epoca, 106_000, linha(40, Some(20.0))))
        .unwrap();
    let mut queda = contexto(110_000);
    queda.link_operacional = false;
    queda.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert!(matches!(
        simulacao.evento(queda),
        AcaoLogica::Stop { parada_id: 2 }
    ));
    let registro_queda = simulacao.registros().last().unwrap();
    assert_eq!(registro_queda.estado.marcador, Some(106_000));
    assert!(registro_queda.estado.stop_pendente);

    // Reconexão e replay da observação já consumida, com autorização antiga,
    // não liberam a parada corrente nem reenviam o comando anterior.
    let mut reconexao_antiga = contexto(120_000);
    reconexao_antiga.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    reconexao_antiga.parada_tratada = Some(1);
    assert_eq!(
        simulacao.evento(reconexao_antiga),
        AcaoLogica::Stop { parada_id: 2 }
    );
    let registro_reconexao = simulacao.registros().last().unwrap();
    assert_eq!(registro_reconexao.estado.epoca, Some(epoca));
    assert_eq!(registro_reconexao.estado.marcador, Some(106_000));
    simulacao
        .publicar(observacao(epoca, 106_000, linha(40, Some(20.0))))
        .unwrap();
    let mut replay = contexto(130_000);
    replay.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    replay.parada_tratada = Some(1);
    assert_eq!(simulacao.evento(replay), AcaoLogica::Stop { parada_id: 2 });

    // Só observação nova, captura posterior ao bloqueio e aceite explícito do
    // ID corrente retomam. A curva espelhada recebe um ID de comando inédito.
    let curva_esquerda = movimento(retomar(
        &mut simulacao,
        epoca,
        139_000,
        140_000,
        linha(-40, Some(-20.0)),
    ));
    assert!(curva_esquerda.id > curva_direita.id);
    assert!((curva_esquerda.wz + 0.5).abs() < 1e-12);
    assert_eq!(curva_esquerda.vx, 0.0, "STOP reinicia a rampa");
    assert!(simulacao.registros().last().unwrap().entregue);
}

#[test]
fn falha_de_calculo_vira_stop_no_mesmo_evento() {
    let epoca = EpocaFonte(42);
    let mut perfil = perfil_seguimento();
    // É finito e não negativo, então o perfil é aceito; a multiplicação pelo
    // erro lateral estoura dentro do cálculo do seguidor, depois da permissão.
    perfil.k_erro = f64::MAX;
    let mut simulacao = Simulacao::nova(Some(perfil_temporal()), Some(perfil), 2);
    let mut ativacao = contexto(0);
    ativacao.ativar_fonte = Some(epoca);
    assert_eq!(
        simulacao.evento(ativacao),
        AcaoLogica::Stop { parada_id: 1 }
    );

    simulacao
        .publicar(observacao(epoca, 500, linha(40, None)))
        .unwrap();
    let mut evento = contexto(1_000);
    autorizar_parada(&mut evento, 1);
    assert_eq!(simulacao.evento(evento), AcaoLogica::Stop { parada_id: 2 });
    let registro = simulacao.registros().last().unwrap();
    assert_eq!(registro.agora_us, 1_000);
    assert_eq!(registro.estado.marcador, Some(500));
    assert!(registro.estado.stop_pendente);
    assert!(registro.entregue);
}

#[test]
fn envio_recusado_e_fila_esgotada_revogam_apos_movimento() {
    let epoca_envio = EpocaFonte(43);
    let mut envio = iniciar_em_movimento(epoca_envio, 2);
    envio.definir_falha_envio(true);
    let mut envio_falhou = contexto(110_000);
    envio_falhou.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(
        envio.evento(envio_falhou),
        AcaoLogica::Stop { parada_id: 2 }
    );
    let registro_envio = envio.registros().last().unwrap();
    assert!(matches!(
        registro_envio.acao_calculada,
        AcaoLogica::Movimento(_)
    ));
    assert_eq!(registro_envio.acao, AcaoLogica::Stop { parada_id: 2 });
    assert!(!registro_envio.entregue);
    assert!(registro_envio.estado.stop_pendente);
    let acao_antiga = envio
        .pendencias()
        .next()
        .expect("a recusa pós-cálculo deve guardar a ação antiga");
    assert_eq!(acao_antiga, registro_envio.acao_calculada);

    // O coletor volta, mas a queda e a reconexão continuam bloqueadas até o
    // STOP corrente ser tratado, a autorização corresponder e chegar linha nova.
    envio.definir_falha_envio(false);
    let mut desconectado = contexto(120_000);
    desconectado.link_operacional = false;
    desconectado.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(
        envio.evento(desconectado),
        AcaoLogica::Stop { parada_id: 2 }
    );
    let mut reconectado = contexto(130_000);
    reconectado.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    reconectado.parada_tratada = Some(1);
    assert_eq!(envio.evento(reconectado), AcaoLogica::Stop { parada_id: 2 });
    assert!(!envio.tentar_reapresentar(acao_antiga));
    assert_eq!(envio.pendencias().next(), None);

    let comando_novo = movimento(retomar(
        &mut envio,
        epoca_envio,
        139_000,
        140_000,
        linha(-20, Some(-10.0)),
    ));
    let id_antigo = match acao_antiga {
        AcaoLogica::Movimento(comando) => comando.id,
        outra => panic!("esperado comando pendente, recebido {outra:?}"),
    };
    assert!(comando_novo.id > id_antigo);
    assert!(envio.registros().last().unwrap().entregue);
    assert!(!envio.tentar_reapresentar(acao_antiga));

    let epoca_fila = EpocaFonte(44);
    let mut fila = iniciar(epoca_fila, 1);
    movimento(retomar(
        &mut fila,
        epoca_fila,
        500,
        1_000,
        linha(0, Some(0.0)),
    ));
    let ativo = movimento(retomar(
        &mut fila,
        epoca_fila,
        50_000,
        100_000,
        linha(0, Some(0.0)),
    ));
    assert!(ativo.vx > 0.0);
    fila.publicar(observacao(epoca_fila, 105_000, linha(0, Some(0.0))))
        .unwrap();
    assert_eq!(
        fila.publicar(observacao(epoca_fila, 106_000, Payload::Ambigua)),
        Err(ErroFila::Capacidade)
    );
    let mut evento_fila_cheia = contexto(110_000);
    evento_fila_cheia.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(
        fila.evento(evento_fila_cheia),
        AcaoLogica::Stop { parada_id: 2 }
    );
    let registro_fila = fila.registros().last().unwrap();
    assert!(registro_fila.estado.stop_pendente);
    assert!(registro_fila.entregue);
}

#[test]
fn aguardando_nao_e_ausente_e_expiracao_ainda_bloqueia() {
    let epoca = EpocaFonte(47);
    let mut simulacao = iniciar_em_movimento(epoca, 4);
    let antes = simulacao.registros().last().unwrap().estado.marcador;
    assert_eq!(antes, Some(50_000));

    let mut aguardando = contexto(150_000);
    aguardando.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    let ação = simulacao.evento_fonte(aguardando, EstadoFonteSimulada::Aguardando);
    assert!(matches!(ação, AcaoLogica::Movimento(_)));
    let registro_aguardando = simulacao.registros().last().unwrap();
    assert_eq!(registro_aguardando.estado.marcador, antes);
    assert!(!registro_aguardando.estado.stop_pendente);

    let mut vencimento = contexto(250_000);
    vencimento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert!(matches!(
        simulacao.evento_fonte(vencimento, EstadoFonteSimulada::Aguardando),
        AcaoLogica::Stop { .. }
    ));
    assert!(simulacao.registros().last().unwrap().estado.stop_pendente);

    let outra_epoca = EpocaFonte(48);
    let mut sem_linha = iniciar_em_movimento(outra_epoca, 4);
    sem_linha
        .publicar(observacao(outra_epoca, 105_000, Payload::Ausente))
        .unwrap();
    let mut ausente = contexto(110_000);
    ausente.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(
        sem_linha.evento_fonte(ausente, EstadoFonteSimulada::Aguardando),
        AcaoLogica::Stop { parada_id: 2 }
    );
    assert_eq!(
        sem_linha.registros().last().unwrap().estado.marcador,
        Some(105_000)
    );
}

#[test]
fn fim_e_erro_de_fonte_bloqueiam_sem_fabricar_ausencia() {
    for (indice, estado) in [EstadoFonteSimulada::Fim, EstadoFonteSimulada::Erro]
        .into_iter()
        .enumerate()
    {
        let epoca = EpocaFonte(49 + indice as u64);
        let mut simulacao = iniciar_em_movimento(epoca, 4);
        let mut evento = contexto(110_000);
        evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
        assert_eq!(
            simulacao.evento_fonte(evento, estado),
            AcaoLogica::Stop { parada_id: 2 }
        );
        let registro = simulacao.registros().last().unwrap();
        assert!(registro.estado.stop_pendente);
        assert_eq!(registro.estado.marcador, Some(50_000));
    }
}

#[test]
fn cruzamento_sem_regra_ambigua_revoga_comando_apos_movimento() {
    let epoca = EpocaFonte(51);
    let mut simulacao = iniciar_em_movimento(epoca, 4);
    simulacao
        .publicar(observacao(epoca, 105_000, Payload::Ambigua))
        .unwrap();
    let mut evento = contexto(110_000);
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(simulacao.evento(evento), AcaoLogica::Stop { parada_id: 2 });
    let registro = simulacao.registros().last().unwrap();
    assert_eq!(registro.estado.marcador, Some(105_000));
    assert!(registro.estado.stop_pendente);
}

#[test]
fn c5b_sem_continuacao_segue_c7_e_revoga_comando() {
    let epoca = EpocaFonte(52);
    let mut simulacao = iniciar_em_movimento(epoca, 4);
    // C5B não produz geometria inventada: sua primeira observação da perda é
    // Ausente, conforme 1D/C7; o quadro continua sendo pré-construído.
    simulacao
        .publicar(observacao(epoca, 105_000, Payload::Ausente))
        .unwrap();
    let mut evento = contexto(110_000);
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert_eq!(simulacao.evento(evento), AcaoLogica::Stop { parada_id: 2 });
    let registro = simulacao.registros().last().unwrap();
    assert_eq!(registro.estado.marcador, Some(105_000));
    assert!(registro.estado.stop_pendente);
}

#[derive(Debug, Clone, Copy)]
struct Supervisao1aSimulada {
    parada_id: u64,
    ultimo_move_aceito_us: u64,
    lease_move_us: u64,
    ultimo_heartbeat_aceito_us: Option<u64>,
}

impl Supervisao1aSimulada {
    fn heartbeat_aceito(&mut self, agora_us: u64) {
        self.ultimo_heartbeat_aceito_us = Some(agora_us);
    }

    fn contexto(&self, agora_us: u64) -> ContextoEvento {
        let mut evento = contexto(agora_us);
        evento.link_operacional = self
            .ultimo_heartbeat_aceito_us
            .is_some_and(|heartbeat_us| heartbeat_us <= agora_us);
        let lease_vigente = agora_us
            .checked_sub(self.ultimo_move_aceito_us)
            .is_some_and(|idade_us| idade_us < self.lease_move_us);
        evento.autorizacao = if lease_vigente {
            AutorizacaoSimulada::Concedida {
                parada_id: self.parada_id,
            }
        } else {
            AutorizacaoSimulada::Revogada
        };
        evento
    }
}

#[test]
fn heartbeat_simulado_nao_estende_lease_de_autorizacao() {
    let epoca = EpocaFonte(45);
    let mut simulacao = iniciar(epoca, 4);
    let primeiro_move = movimento(retomar(
        &mut simulacao,
        epoca,
        500,
        1_000,
        linha(0, Some(0.0)),
    ));
    assert_eq!(primeiro_move.vx, 0.0);

    // A ativação inicial exige STOP e captura posterior, então o primeiro MOVE
    // lógico ocorre em 1 ms. A supervisão de teste injeta os sinais 1A: heartbeat
    // aceito 100 ms depois e lease MOVE original de 150 ms; nada passa por parser.
    let mut supervisao = Supervisao1aSimulada {
        parada_id: 1,
        ultimo_move_aceito_us: 1_000,
        lease_move_us: 150_000,
        ultimo_heartbeat_aceito_us: None,
    };
    supervisao.heartbeat_aceito(101_000);
    simulacao
        .publicar(observacao(epoca, 100_000, linha(0, Some(0.0))))
        .unwrap();
    let movimento_apos_heartbeat = movimento(simulacao.evento(supervisao.contexto(101_000)));
    assert!(movimento_apos_heartbeat.vx > 0.0);

    // Aos 150 ms da aceitação MOVE, a sessão ainda sinaliza link operacional,
    // mas o heartbeat não renova a lease nem a autorização de MOVE.
    let lease_expirada = supervisao.contexto(151_000);
    assert!(lease_expirada.link_operacional);
    assert_eq!(lease_expirada.autorizacao, AutorizacaoSimulada::Revogada);
    assert!(matches!(
        simulacao.evento(lease_expirada),
        AcaoLogica::Stop { .. }
    ));
    let registro = simulacao.registros().last().unwrap();
    assert!(registro.estado.stop_pendente);
    assert_eq!(registro.estado.epoca, Some(epoca));
    assert_eq!(registro.estado.marcador, Some(100_000));
    assert!(registro.entregue);
}

#[test]
fn perfil_invalido_e_silencio_de_camera_bloqueiam_sem_resetar_m() {
    let epoca = EpocaFonte(46);
    let mut sem_perfil = Simulacao::nova(Some(perfil_temporal()), None, 2);
    let mut ativacao = contexto(0);
    ativacao.ativar_fonte = Some(epoca);
    assert!(matches!(
        sem_perfil.evento(ativacao),
        AcaoLogica::Stop { .. }
    ));
    sem_perfil
        .publicar(observacao(epoca, 500, linha(0, Some(0.0))))
        .unwrap();
    let mut sem_perfil_evento = contexto(1_000);
    sem_perfil_evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    sem_perfil_evento.parada_tratada = Some(1);
    assert!(matches!(
        sem_perfil.evento(sem_perfil_evento),
        AcaoLogica::Stop { .. }
    ));
    assert_eq!(sem_perfil.registros().last().unwrap().estado.marcador, None);

    let mut simulacao = iniciar(epoca, 2);
    movimento(retomar(
        &mut simulacao,
        epoca,
        500,
        1_000,
        linha(0, Some(0.0)),
    ));
    movimento(retomar(
        &mut simulacao,
        epoca,
        99_000,
        100_000,
        linha(0, Some(0.0)),
    ));
    // Nenhum publish representa silêncio de câmera, não um quadro Ausente.
    let mut silencio = contexto(299_000);
    silencio.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    assert!(matches!(
        simulacao.evento(silencio),
        AcaoLogica::Stop { .. }
    ));
    let registro = simulacao.registros().last().unwrap();
    assert!(registro.estado.stop_pendente);
    assert_eq!(registro.estado.epoca, Some(epoca));
    assert_eq!(registro.estado.marcador, Some(99_000));
}
