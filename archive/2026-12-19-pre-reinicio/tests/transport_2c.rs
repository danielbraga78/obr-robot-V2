#[path = "fixtures/transport_2c.rs"]
mod fixture;

use fixture::{Fragment, Transport, TransportError, TransportState};

#[test]
fn endpoints_exchange_ordered_stream_bytes_with_partial_and_coalesced_reads() {
    // These are application-level stream reads; they do not prove physical USB
    // packet or device read boundaries.
    let (mut pi, mut mega) = Transport::pair();
    assert!(pi.is_connected());
    assert!(mega.is_connected());

    pi.send(Fragment::new(b"ab".to_vec())).unwrap();
    pi.send(Fragment::new(b"cde".to_vec())).unwrap();
    pi.send(Fragment::new(b"f".to_vec())).unwrap();

    let first = mega.receive(4).unwrap().unwrap();
    assert_eq!(first.as_ref(), b"abcd");
    assert_eq!(first.len(), 4);
    assert!(!first.is_empty());
    assert_eq!(
        mega.receive(8).unwrap(),
        Some(Fragment::new(b"ef".to_vec()))
    );
    assert_eq!(mega.receive(8).unwrap(), None);

    mega.send(Fragment::new(b"reply".to_vec())).unwrap();
    assert_eq!(pi.receive(2).unwrap(), Some(Fragment::new(b"re".to_vec())));
    assert_eq!(pi.receive(8).unwrap(), Some(Fragment::new(b"ply".to_vec())));
    assert_eq!(pi.receive(0).unwrap(), None);
}

#[test]
fn received_bytes_are_consumed_once_and_drain_returns_only_unread_bytes() {
    let (mut sender, mut receiver) = Transport::pair();
    sender.send(Fragment::new(b"stream".to_vec())).unwrap();

    assert_eq!(
        receiver.receive(3).unwrap(),
        Some(Fragment::new(b"str".to_vec()))
    );
    assert_eq!(receiver.drain(), [Fragment::new(b"eam".to_vec())]);
    assert!(receiver.drain().is_empty());
}

#[test]
fn disconnect_and_reconnect_discard_pending_bytes_in_both_directions() {
    let (mut pi, mut mega) = Transport::pair();
    pi.send(Fragment::new(b"pending for mega".to_vec()))
        .unwrap();
    mega.send(Fragment::new(b"pending for pi".to_vec()))
        .unwrap();

    pi.inject_disconnect();
    assert_eq!(pi.state(), TransportState::Disconnected);
    assert_eq!(mega.state(), TransportState::Disconnected);
    assert_eq!(
        pi.send(Fragment::new(b"not sent".to_vec())),
        Err(TransportError::DisconnectedWhileSending)
    );
    assert_eq!(
        mega.receive(64),
        Err(TransportError::DisconnectedWhileReceiving)
    );

    mega.reconnect().unwrap();
    assert_eq!(pi.state(), TransportState::Connected);
    assert_eq!(mega.state(), TransportState::Connected);
    assert_eq!(pi.receive(64).unwrap(), None);
    assert_eq!(mega.receive(64).unwrap(), None);

    pi.send(Fragment::new(b"new to mega".to_vec())).unwrap();
    mega.send(Fragment::new(b"new to pi".to_vec())).unwrap();
    assert_eq!(
        mega.receive(64).unwrap(),
        Some(Fragment::new(b"new to mega".to_vec()))
    );
    assert_eq!(
        pi.receive(64).unwrap(),
        Some(Fragment::new(b"new to pi".to_vec()))
    );

    pi.inject_local_disconnect();
    assert_eq!(mega.state(), TransportState::Disconnected);
    pi.reconnect().unwrap();
}

#[test]
fn reconnect_while_connected_preserves_pending_bytes_in_both_directions() {
    let (mut pi, mut mega) = Transport::pair();
    pi.send(Fragment::new(b"pending for mega".to_vec()))
        .unwrap();
    mega.send(Fragment::new(b"pending for pi".to_vec()))
        .unwrap();

    pi.reconnect().unwrap();

    assert_eq!(
        mega.receive(64).unwrap(),
        Some(Fragment::new(b"pending for mega".to_vec()))
    );
    assert_eq!(
        pi.receive(64).unwrap(),
        Some(Fragment::new(b"pending for pi".to_vec()))
    );
}

#[test]
fn remote_termination_and_close_are_terminal_until_reconnection_or_rejected() {
    let (mut pi, mut mega) = Transport::pair();
    pi.inject_remote_termination();
    assert_eq!(pi.receive(1), Err(TransportError::RemoteTerminated));
    assert_eq!(
        mega.send(Fragment::new(b"blocked".to_vec())),
        Err(TransportError::DisconnectedWhileSending)
    );
    mega.reconnect().unwrap();

    pi.close();
    assert!(pi.is_closed());
    assert_eq!(mega.state(), TransportState::Disconnected);
    assert_eq!(pi.reconnect(), Err(TransportError::TransportClosed));
    assert_eq!(
        pi.send(Fragment::new(b"closed".to_vec())),
        Err(TransportError::TransportClosed)
    );
}
