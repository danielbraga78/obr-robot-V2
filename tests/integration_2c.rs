#[allow(dead_code, clippy::empty_line_after_doc_comments)]
#[path = "fixtures/clock_2c.rs"]
mod fixture_clock;

#[allow(dead_code)]
#[path = "fixtures/frames_2c.rs"]
mod fixture_frames;

#[allow(dead_code)]
#[path = "fixtures/transport_2c.rs"]
mod fixture_transport;

use fixture_clock::MonotonicClock;
use fixture_frames::{DominioFonte, EstadoCaptura, FilaFrames};
use fixture_transport::Transport;

// Função auxiliar para gerar uma amostra de quadro, igual ao usado em frames_2c.rs
fn amostra(
    dominio: DominioFonte,
    epoca: u64,
    sequencia_id: &str,
    indice: u32,
) -> fixture_frames::Amostra {
    fixture_frames::gerar_amostra(
        dominio,
        fixture_frames::EpocaFonte(epoca),
        sequencia_id,
        indice,
    )
    .expect("sequência e índice válidos")
}

#[test]
fn integração_2c_avanca_tempo_entrega_quadro_e_injeta_desconexao() {
    // --- Setup: criar pares de transporte, clock e fila de quadros ---
    let (mut pi, mut mega) = Transport::pair();
    let mut clock = MonotonicClock::novo();
    let dominio = DominioFonte(7);
    let mut fila = FilaFrames::nova(dominio, fixture_frames::EpocaFonte(1));

    // --- Avançar tempo monotônico ---
    clock.avancar(1000).unwrap();
    assert_eq!(clock.agora(), 1000);

    // --- Entregar quadro com timestamp ---
    let quadro = amostra(dominio, 1, "c1-normal", 0);
    fila.entregar(quadro.clone()).unwrap();
    assert_eq!(fila.consumir(), EstadoCaptura::Quadro(quadro));

    // --- Enviar timestamp pelo transporte ---
    let ts_bytes = clock.agora().to_le_bytes();
    pi.send(fixture_transport::Fragment::new(ts_bytes.to_vec()))
        .unwrap();

    // Ler só os quatro primeiros bytes; o restante permanece pendente até desconectar.
    let recebido = mega.receive(4).unwrap();
    // receive returns Result<Option<Fragment>, TransportError>
    assert_eq!(
        recebido,
        Some(fixture_transport::Fragment::new(ts_bytes[..4].to_vec())),
        "deve receber exatamente os primeiros quatro bytes do timestamp"
    );

    // --- Injetar desconexão bidirecional sem dispositivo ---
    pi.inject_disconnect();
    assert_eq!(pi.state(), fixture_transport::TransportState::Disconnected);
    assert_eq!(
        mega.state(),
        fixture_transport::TransportState::Disconnected
    );

    // Verificar que enviar/receber falha após desconexão
    let envio_errado = pi.send(fixture_transport::Fragment::new(b"pos-disconnect".to_vec()));
    assert!(
        envio_errado.is_err(),
        "envio após inject_disconnect deve falhar"
    );

    let recebimento_resultado = mega.receive(64);
    // receive returns Result<Option<Fragment>, TransportError>
    let is_error = recebimento_resultado.is_err();
    assert!(
        is_error,
        "recebimento após inject_disconnect deve indicar erro"
    );

    // --- Reconexão bidirecional ---
    mega.reconnect().unwrap();
    assert_eq!(pi.state(), fixture_transport::TransportState::Connected);
    assert_eq!(mega.state(), fixture_transport::TransportState::Connected);

    // Verificar que bytes novos podem ser enviados após reconexão
    pi.send(fixture_transport::Fragment::new(b"apos-reconexao".to_vec()))
        .unwrap();
    let lido = mega.receive(64).unwrap();
    assert_eq!(
        lido,
        Some(fixture_transport::Fragment::new(b"apos-reconexao".to_vec()))
    );

    // Limpeza: drenar bytes remanescentes (order and cleanliness check)
    let drenado = pi.drain();
    assert!(
        drenado.is_empty(),
        "deveria estar vazio após consumir o que foi enviado; got {:?}",
        drenado
    );

    let drenado_mega = mega.drain();
    assert!(
        drenado_mega.is_empty(),
        "deveria estar vazio no parceiro após drenagem; got {:?}",
        drenado_mega
    );
}

#[test]
fn integração_2c_desconexao_reconexao_basica() {
    // --- Setup: teste básico de desconexão e reconexão usando transporte ---
    let (mut pi, mut mega) = Transport::pair();

    // Enviar mensagem inicial
    pi.send(fixture_transport::Fragment::new(b"hello".to_vec()))
        .unwrap();
    assert!(mega.is_connected());

    // Receber na outra extremidade
    let recebido = mega.receive(64).unwrap();
    assert_eq!(
        recebido,
        Some(fixture_transport::Fragment::new(b"hello".to_vec()))
    );

    // Injetar desconexão unilateral de Pi
    pi.inject_disconnect();
    assert_eq!(pi.state(), fixture_transport::TransportState::Disconnected);
    assert!(!mega.is_connected());

    // Tentativa de enviar após desconexão deve falhar
    let err = pi.send(fixture_transport::Fragment::new(
        b"after-disconnect".to_vec(),
    ));
    assert!(err.is_err(), "envio após desconexão deve falhar");

    // Reconexão
    mega.reconnect().unwrap();
    assert_eq!(pi.state(), fixture_transport::TransportState::Connected);
    assert_eq!(mega.state(), fixture_transport::TransportState::Connected);

    // Verificar comunicação restaurada
    pi.send(fixture_transport::Fragment::new(b"apos-reconexao".to_vec()))
        .unwrap();
    let lido = mega.receive(64).unwrap();
    assert_eq!(
        lido,
        Some(fixture_transport::Fragment::new(b"apos-reconexao".to_vec()))
    );

    // Drenar e verificar limpeza
    let restante = pi.drain();
    assert!(restante.is_empty(), "deve ficar limpo após drenagem");
    let restante_mega = mega.drain();
    assert!(
        restante_mega.is_empty(),
        "partner deve ficar limpo após drenagem"
    );
}
