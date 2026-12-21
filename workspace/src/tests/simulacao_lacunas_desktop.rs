mod support;

use obr_robot::control::seguimento::{AcaoLogica, PerfilSeguimento, Seguidor};
use obr_robot::control::temporal::{
    AutorizacaoSimulada, ContextoEvento, EventoLacuna, PerfilTemporal,
};
use obr_robot::vision::observacao::{DominioGeometria, LinhaValida, Observacao, Payload};
use obr_robot::vision::preparacao::Roi;
use obr_robot::vision::quadro::{Envelope, EpocaFonte};
use support::simulacao::Simulacao;

/// Tolerância para comparações de ponto flutuante na velocidade do robô.
const EPSILON: f64 = 1e-6;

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

fn ultimo_parada_id(simulacao: &Simulacao) -> u64 {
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
    let parada_id = ultimo_parada_id(simulacao);
    simulacao
        .publicar(observacao(epoca, captura_us, linha_payload))
        .expect("a fila do cenario deve aceitar a observacao sintetica");
    let mut evento = contexto(agora_us);
    autorizar_parada(&mut evento, parada_id);
    simulacao.evento(evento)
}

fn retorno_com_lacuna(
    simulacao: &mut Simulacao,
    epoca: EpocaFonte,
    captura_us: u64,
    agora_us: u64,
    linha_payload: Payload,
    lacuna: EventoLacuna,
) -> AcaoLogica {
    let parada_id = ultimo_parada_id(simulacao);
    simulacao
        .publicar(observacao(epoca, captura_us, linha_payload))
        .expect("a fila do cenario deve aceitar a observacao sintetica");
    let mut evento = contexto(agora_us);
    evento.lacuna = lacuna;
    autorizar_parada(&mut evento, parada_id);
    simulacao.evento(evento)
}

fn movimento(acao: AcaoLogica) -> obr_robot::control::seguimento::Comando {
    match acao {
        AcaoLogica::Movimento(comando) => comando,
        outra => panic!("esperado Movimento, recebido {outra:?}"),
    }
}

/// (a) perfil_valido do Seguidor com valores fora de domínio não avança M nem move.
///
/// Um perfil com wz_max > 1.0 viola o domínio (wz_max <= 1.0). O Seguidor
/// reporta perfil invalido, decidir nao produz Movimento, e o marcador M
/// do controlador temporal nao avança (configuracao invalida bloqueia o lote).
#[test]
fn perfil_valido_fora_dominio_nao_avanca_m_nao_move() {
    let epoca = EpocaFonte(61);

    // Perfil fora de domínio: wz_max = 2.0 viola wz_max <= 1.0
    let mut perfil_fora = perfil_seguimento();
    perfil_fora.wz_max = 2.0;

    // O Seguidor reporta perfil invalido
    let seguidor = Seguidor::novo(Some(perfil_fora));
    assert!(
        !seguidor.perfil_valido(),
        "perfil fora de domínio deve ser invalido"
    );

    // Via Simulacao: perfil invalido não produz Movimento nem avança M
    let mut sim = Simulacao::nova(Some(perfil_temporal()), Some(perfil_fora), 4);

    let mut ativacao = contexto(0);
    ativacao.ativar_fonte = Some(epoca);
    assert!(matches!(sim.evento(ativacao), AcaoLogica::Stop { .. }));

    sim.publicar(observacao(epoca, 500, linha(0, Some(0.0))))
        .unwrap();
    let mut evento = contexto(1_000);
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    evento.parada_tratada = Some(1);
    let acao = sim.evento(evento);

    // Não é Movimento: perfil invalido bloqueia a decisão do seguidor
    assert!(
        !matches!(acao, AcaoLogica::Movimento(_)),
        "perfil fora de domínio não deve produzir Movimento, recebeu {acao:?}"
    );

    // M não avançou: marcador permanece None (configuracao invalida bloqueia o lote)
    let registro = sim.registros().last().unwrap();
    assert_eq!(
        registro.estado.marcador, None,
        "M não deve avançar com perfil fora de domínio"
    );
}

/// (b) janela de lacuna 100/101ms com EventoLacuna::Inicio/Encerrar no fluxo
/// integrado, exigindo Valida nova e movimento reduzido conforme contrato.
///
/// A janela de lacuna é [0, 100] ms: em 100 ms ainda está aberta, em 101 ms
/// expirou (JANELA_LACUNA_US = 100_000 µs). Dentro da janela, com Valida nova,
/// o movimento é reduzido (teto vx_lacuna = 0.1). Fora da janela, STOP.
#[test]
fn janela_lacuna_100ms_aberta_101ms_encerra_com_valida_nova_e_movimento_reduzido() {
    let epoca = EpocaFonte(62);
    let mut sim = iniciar(epoca, 8);

    // Em movimento normal antes da lacuna (vx chega a vx_nominal = 0.5)
    movimento(retomar(&mut sim, epoca, 500, 1_000, linha(0, Some(0.0))));
    movimento(retomar(
        &mut sim,
        epoca,
        50_000,
        100_000,
        linha(0, Some(0.0)),
    ));

    // Inicio da lacuna em t=200_000 com Valida nova: janela abre, movimento reduzido
    // (delta de 100 ms desde o evento anterior permite a rampa alcançar o teto)
    let acao_inicio = retorno_com_lacuna(
        &mut sim,
        epoca,
        195_000,
        200_000,
        linha(0, Some(0.0)),
        EventoLacuna::Inicio,
    );
    let comando_inicio = match acao_inicio {
        AcaoLogica::Movimento(c) => c,
        outra => panic!("esperado Movimento na janela aberta, recebido {outra:?}"),
    };
    assert!(
        comando_inicio.vx > 0.0,
        "movimento dentro da janela deve avançar"
    );
    assert!(
        comando_inicio.vx <= 0.1 + EPSILON,
        "vx na lacuna deve ser <= vx_lacuna=0.1+epsilon, recebeu {}",
        comando_inicio.vx
    );

    // Ainda dentro da janela em t=300_000 (fronteira: 100 ms ainda aberta, <=)
    let acao_dentro = retorno_com_lacuna(
        &mut sim,
        epoca,
        295_000,
        300_000,
        linha(0, Some(0.0)),
        EventoLacuna::Nenhum,
    );
    assert!(
        matches!(acao_dentro, AcaoLogica::Movimento(_)),
        "janela ainda aberta em 100 ms deve permitir movimento"
    );

    // Em t=300_001 a janela expirou (101 ms > 100 ms desde o Inicio em 200_000): STOP
    let acao_fora = retorno_com_lacuna(
        &mut sim,
        epoca,
        295_001,
        300_001,
        linha(0, Some(0.0)),
        EventoLacuna::Nenhum,
    );
    assert!(
        matches!(acao_fora, AcaoLogica::Stop { .. }),
        "janela vencida em 101 ms deve bloquear com STOP"
    );
    let registro_fora = sim.registros().last().unwrap();
    assert!(
        registro_fora.estado.stop_pendente,
        "janela vencida deve deixar STOP pendente"
    );
}

/// (b, continuação) EventoLacuna::Encerrar fecha a janela para eventos
/// subsequentes, removendo a redução de movimento.
#[test]
fn evento_lacuna_encerrar_fecha_janela_e_remove_reducao() {
    let epoca = EpocaFonte(63);
    let mut sim = iniciar(epoca, 8);

    // Em movimento antes da lacuna (vx chega a vx_nominal = 0.5)
    movimento(retomar(&mut sim, epoca, 500, 1_000, linha(0, Some(0.0))));
    movimento(retomar(
        &mut sim,
        epoca,
        50_000,
        100_000,
        linha(0, Some(0.0)),
    ));

    // Inicio da lacuna em t=200_000: movimento reduzido (vx <= vx_lacuna)
    let acao_inicio = retorno_com_lacuna(
        &mut sim,
        epoca,
        195_000,
        200_000,
        linha(0, Some(0.0)),
        EventoLacuna::Inicio,
    );
    let comando_inicio = match acao_inicio {
        AcaoLogica::Movimento(c) => c,
        outra => panic!("esperado Movimento na lacuna, recebido {outra:?}"),
    };
    assert!(
        comando_inicio.vx <= 0.1 + EPSILON,
        "vx na lacuna deve ser <= vx_lacuna=0.1+epsilon, recebeu {}",
        comando_inicio.vx
    );

    // Encerrar fecha a janela para o futuro (limpa lacuna_desde_us).
    // Neste evento a janela ainda esta aberta (50 ms < 100 ms desde o Inicio),
    // mas Encerrar limpa lacuna_desde_us para eventos posteriores.
    // A reducao ainda se aplica neste evento porque a janela estava aberta
    // quando a Valida foi aceita.
    let acao_encerrar = retorno_com_lacuna(
        &mut sim,
        epoca,
        245_000,
        250_000,
        linha(0, Some(0.0)),
        EventoLacuna::Encerrar,
    );
    let comando_encerrar = match acao_encerrar {
        AcaoLogica::Movimento(c) => c,
        outra => panic!("esperado Movimento ao encerrar, recebido {outra:?}"),
    };
    assert!(
        comando_encerrar.vx <= 0.1 + EPSILON,
        "no evento Encerrar, janela ainda aberta, vx deve estar <= 0.1+epsilon, recebeu {}",
        comando_encerrar.vx
    );

    // Proximo evento sem janela de lacuna: movimento nao reduzido
    // (lacuna_desde_us foi limpo pelo Encerrar em 250_000)
    let acao_sem_lacuna = retorno_com_lacuna(
        &mut sim,
        epoca,
        295_000,
        300_000,
        linha(0, Some(0.0)),
        EventoLacuna::Nenhum,
    );
    let comando_sem_lacuna = match acao_sem_lacuna {
        AcaoLogica::Movimento(c) => c,
        outra => panic!("esperado Movimento sem janela de lacuna, recebido {outra:?}"),
    };
    assert!(
        comando_sem_lacuna.vx > 0.1 + EPSILON,
        "sem janela de lacuna aberta, vx nao deve ser reduzido (recebeu {})",
        comando_sem_lacuna.vx
    );
}

/// (c) regressão de agora_us bloqueia sem avanço oculto.
///
/// Quando agora_us regredir (valor menor que o último visto), o relógio
/// recusa, o controlador temporal entra em falha terminal e o Seguidor
/// bloqueia. O marcador M não avança (não há avanço oculto).
#[test]
fn regressao_agora_us_bloqueia_sem_avanco_oculto() {
    let epoca = EpocaFonte(64);
    let mut sim = iniciar(epoca, 8);

    // Em movimento em t=10_000, marcador avança para a captura aceita (500)
    movimento(retomar(&mut sim, epoca, 500, 10_000, linha(0, Some(0.0))));
    let marcador_antes = sim.registros().last().unwrap().estado.marcador;
    assert_eq!(marcador_antes, Some(500));

    // Regressao: agora_us volta de 10_000 para 5_000
    sim.publicar(observacao(epoca, 5_500, linha(0, Some(0.0))))
        .unwrap();
    let mut evento = contexto(5_000);
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    evento.parada_tratada = Some(1);
    let acao = sim.evento(evento);

    // Deve bloquear: regressao do relógio não avança M nem produz movimento
    assert!(
        !matches!(acao, AcaoLogica::Movimento(_)),
        "regressão de agora_us não deve produzir Movimento, recebeu {acao:?}"
    );

    // M não avançou (não há avanço oculto): marcador permanece no valor anterior
    let registro = sim.registros().last().unwrap();
    assert_eq!(
        registro.estado.marcador,
        Some(500),
        "M não deve avançar com regressão de agora_us"
    );
    assert!(
        registro.estado.stop_pendente,
        "regressão deve deixar STOP pendente"
    );
}

/// (d) entregue == true não significa ACK físico nem confirmação de atuação.
///
/// Ação aceita somente pelo coletor em memória do simulador desktop.
/// Documentação em tests/support/simulacao.rs (campo RegistroSimulado.entregue):
/// "Ação aceita somente pelo coletor em memória; não é ACK nem t_zero."
///
/// Um Stop também tem entregue == true, provando que entregue não implica
/// aceitação física de movimento. O coletor aceita qualquer ação válida
/// (Movimento ou Stop) sem distinguir transmissão serial nem robô imóvel.
#[test]
fn entregue_true_nao_eh_ack_fisico() {
    let epoca = EpocaFonte(65);
    let mut sim = iniciar(epoca, 8);

    // Produz um Movimento com entregue == true: aceito pelo coletor em memória,
    // mas não é confirmação física (ACK) de transmissão nem de atuação.
    movimento(retomar(&mut sim, epoca, 500, 1_000, linha(0, Some(0.0))));
    let registro = sim.registros().last().unwrap();
    assert!(
        registro.entregue,
        "coletor em memória deve aceitar a ação de Movimento"
    );

    // Produz um Stop com entregue == true: Stop também é "entregue" pelo
    // coletor, provando que entregue não implica ACK físico de movimento.
    sim.publicar(observacao(epoca, 105_000, Payload::Ausente))
        .unwrap();
    let mut evento = contexto(110_000);
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    evento.parada_tratada = Some(1);
    let acao_stop = sim.evento(evento);
    assert!(
        matches!(acao_stop, AcaoLogica::Stop { .. }),
        "esperado Stop com observação Ausente, recebeu {acao_stop:?}"
    );

    let registro_stop = sim.registros().last().unwrap();
    assert!(
        registro_stop.entregue,
        "Stop também é 'entregue' pelo coletor em memória"
    );

    // Assert explícito da documentação: entregue == true NÃO é ACK físico.
    // Fonte: tests/support/simulacao.rs, RegistroSimulado.entregue.
    assert!(registro_stop.entregue);
    // Como este é teste desktop sem hardware, entregue é unicamente
    // aceitação em memória do coletor simulado.
}

/// (d, continuação) entregue == false para ação bloqueada.
///
/// O coletor em memória recusa ações Bloqueada (coletar retorna false),
/// provando que entregue não é um resultado tautológico: nem toda ação
/// calculada é aceita pelo coletor.
#[test]
fn entregue_falso_para_acao_bloqueada() {
    let epoca = EpocaFonte(66);
    let mut sim = iniciar(epoca, 8);

    // Movimento válido é entregue (aceito pelo coletor em memória).
    movimento(retomar(&mut sim, epoca, 500, 1_000, linha(0, Some(0.0))));
    let registro_ok = sim.registros().last().unwrap();
    assert!(
        registro_ok.entregue,
        "Movimento válido deve ser entregue pelo coletor em memória"
    );

    // Regressão de agora_us (de 1_000 para 500) produz ação Bloqueada,
    // que não é entregue pelo coletor em memória.
    sim.publicar(observacao(epoca, 500, linha(0, Some(0.0))))
        .unwrap();
    let mut evento = contexto(500);
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id: 1 };
    evento.parada_tratada = Some(1);
    let acao_bloqueada = sim.evento(evento);
    assert!(
        matches!(acao_bloqueada, AcaoLogica::Bloqueada),
        "regressão deve produzir Bloqueada, recebeu {acao_bloqueada:?}"
    );

    let registro_bloqueado = sim.registros().last().unwrap();
    assert!(
        !registro_bloqueado.entregue,
        "ação Bloqueada não deve ser entregue pelo coletor em memória"
    );
}

/// (e) Valida velha ou inválida dentro da janela de lacuna leva a STOP.
///
/// Quando a janela de lacuna está aberta e nenhuma Valida nova é aceita no
/// evento (observação velha — timestamp <= marcador — ou payload inválido),
/// o controlador solicita STOP (conforme JANELA_LACUNA_US).
#[test]
fn valida_velha_ou_invalida_na_janela_leva_stop() {
    let epoca = EpocaFonte(67);
    let mut sim = iniciar(epoca, 8);

    // Estabelece marcador com uma Valida aceita em t=100_000.
    movimento(retomar(&mut sim, epoca, 500, 100_000, linha(0, Some(0.0))));
    let marcador = sim.registros().last().unwrap().estado.marcador;
    assert_eq!(marcador, Some(500));

    // Abre janela de lacuna com Inicio em t=200_000.
    let acao_inicio = retorno_com_lacuna(
        &mut sim,
        epoca,
        195_000,
        200_000,
        linha(0, Some(0.0)),
        EventoLacuna::Inicio,
    );
    assert!(
        matches!(acao_inicio, AcaoLogica::Movimento(_)),
        "janela aberta deve permitir movimento com Valida nova"
    );

    // Valida velha: timestamp de captura (500) <= marcador (500), ignorada.
    // Janela ainda aberta (t=250_000, 50 ms < 100 ms desde o Inicio).
    let acao_velha = retorno_com_lacuna(
        &mut sim,
        epoca,
        500, // captura antiga, <= marcador
        250_000,
        linha(0, Some(0.0)),
        EventoLacuna::Nenhum,
    );
    assert!(
        matches!(acao_velha, AcaoLogica::Stop { .. }),
        "Valida velha na janela aberta deve causar STOP, recebeu {acao_velha:?}"
    );
    let registro_velha = sim.registros().last().unwrap();
    assert!(
        registro_velha.estado.stop_pendente,
        "Valida velha deve deixar STOP pendente"
    );

    // Payload inválido (Ausente) na janela aberta também causa STOP.
    // Re-arme a parada para continuar após o STOP anterior.
    let parada_id = ultimo_parada_id(&sim);
    sim.publicar(observacao(epoca, 300_000, Payload::Ausente))
        .unwrap();
    let mut evento = contexto(300_000);
    evento.lacuna = EventoLacuna::Nenhum; // janela já foi fechada pelo STOP acima
    evento.autorizacao = AutorizacaoSimulada::Concedida { parada_id };
    evento.parada_tratada = Some(parada_id);
    let acao_invalida = sim.evento(evento);
    assert!(
        matches!(acao_invalida, AcaoLogica::Stop { .. }),
        "payload inválido deve causar STOP, recebeu {acao_invalida:?}"
    );
}

/// (f) Inicio sobre lacuna aberta preserva o timestamp original.
///
/// Chamar EventoLacuna::Inicio quando lacuna_desde_us já está definido não
/// deve sobrescrever o timestamp de abertura da janela.
#[test]
fn inicio_sobre_lacuna_aberta_preserva_timestamp() {
    let epoca = EpocaFonte(68);
    let mut sim = iniciar(epoca, 8);

    // Em movimento antes da lacuna.
    movimento(retomar(&mut sim, epoca, 500, 1_000, linha(0, Some(0.0))));
    movimento(retomar(
        &mut sim,
        epoca,
        50_000,
        100_000,
        linha(0, Some(0.0)),
    ));

    // Primeiro Inicio abre a janela em t=200_000 (lacuna_desde_us = 200_000).
    let acao_inicio1 = retorno_com_lacuna(
        &mut sim,
        epoca,
        195_000,
        200_000,
        linha(0, Some(0.0)),
        EventoLacuna::Inicio,
    );
    assert!(
        matches!(acao_inicio1, AcaoLogica::Movimento(_)),
        "primeiro Inicio deve abrir janela e permitir movimento"
    );

    // Segundo Inicio sobre lacuna já aberta em t=250_000: deve preservar
    // lacuna_desde_us = 200_000 (não resetar para 250_000).
    let acao_inicio2 = retorno_com_lacuna(
        &mut sim,
        epoca,
        245_000,
        250_000,
        linha(0, Some(0.0)),
        EventoLacuna::Inicio,
    );
    assert!(
        matches!(acao_inicio2, AcaoLogica::Movimento(_)),
        "segundo Inicio sobre janela aberta deve permitir movimento"
    );

    // A janela expira 100 ms após o PRIMEIRO Inicio (t=300_000), não após o
    // segundo. Em t=300_001 ainda está dentro (100 ms == limite, <= abre).
    let acao_dentro = retorno_com_lacuna(
        &mut sim,
        epoca,
        295_000,
        300_000,
        linha(0, Some(0.0)),
        EventoLacuna::Nenhum,
    );
    assert!(
        matches!(acao_dentro, AcaoLogica::Movimento(_)),
        "em 100 ms após o primeiro Inicio a janela ainda está aberta"
    );

    // Em t=300_001 (101 ms após o primeiro Inicio) a janela expirou: STOP.
    let acao_fora = retorno_com_lacuna(
        &mut sim,
        epoca,
        295_001,
        300_001,
        linha(0, Some(0.0)),
        EventoLacuna::Nenhum,
    );
    assert!(
        matches!(acao_fora, AcaoLogica::Stop { .. }),
        "em 101 ms após o primeiro Inicio a janela expirou, STOP"
    );
    let registro_fora = sim.registros().last().unwrap();
    assert!(
        registro_fora.estado.stop_pendente,
        "janela expirada deve deixar STOP pendente"
    );
}

// Gap documentada: estado terminal do ControladorTemporal.
//
// O campo `terminal` do ControladorTemporal não é exposto pela API pública
// de `Simulacao` (somente `evento`, `registros`, `publicar`,
// `definir_falha_envio`, `tentar_reapresentar`, `evento_fonte`). Quando
// observável por meio de ações repetidamente `Bloqueada` após uma condição
// terminal (ex.: regressão de relógio), o estado terminal deve ser
// assertado. Até que a interface expõe `terminal`, este comportamento fica
// documentado como lacuna e é indiretamente coberto por
// `regressao_agora_us_bloqueia_sem_avanco_oculto`, que verifica `Bloqueada`
// e `stop_pendente` após regressão.
