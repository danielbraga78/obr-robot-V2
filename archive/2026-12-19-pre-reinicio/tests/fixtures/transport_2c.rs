//! In-memory bidirectional byte-stream transport used by the 2C tests.
//!
//! Reads may return part of a write or bytes spanning multiple writes. This is
//! an application-level stream model; it does not model physical USB packets.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// Error type for the transport layer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransportError {
    /// The transport was disconnected while data was pending transmission.
    DisconnectedWhileSending,
    /// The transport was disconnected while data was pending reception.
    DisconnectedWhileReceiving,
    /// Attempted to send/receive after explicit close.
    TransportClosed,
    /// The remote side terminated the connection.
    RemoteTerminated,
}

/// State of one endpoint in the shared connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportState {
    /// Connected and operational.
    Connected,
    /// Disconnected, pending reconnection.
    Disconnected,
    /// This endpoint has been closed permanently.
    Closed,
}

/// Bytes returned by one stream read. Its size is determined by the read limit,
/// not by the size of any individual write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment(pub Vec<u8>);

impl Fragment {
    pub fn new(data: Vec<u8>) -> Self {
        Self(data)
    }

    pub fn as_ref(&self) -> &[u8] {
        &self.0
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Debug)]
struct Connection {
    /// Bytes waiting to be read by each endpoint.
    incoming: [VecDeque<u8>; 2],
    connected: bool,
    closed: [bool; 2],
    remote_terminated: [bool; 2],
}

/// One endpoint of an in-memory, bidirectional byte stream.
#[derive(Debug)]
pub struct Transport {
    connection: Rc<RefCell<Connection>>,
    side: usize,
}

impl Transport {
    /// Create two connected endpoints. Each endpoint's writes become bytes
    /// available to the other endpoint, in order.
    pub fn pair() -> (Self, Self) {
        let connection = Rc::new(RefCell::new(Connection {
            incoming: std::array::from_fn(|_| VecDeque::new()),
            connected: true,
            closed: [false; 2],
            remote_terminated: [false; 2],
        }));
        (
            Self {
                connection: Rc::clone(&connection),
                side: 0,
            },
            Self {
                connection,
                side: 1,
            },
        )
    }

    fn peer(&self) -> usize {
        1 - self.side
    }

    /// Get this endpoint's view of the connection state.
    pub fn state(&self) -> TransportState {
        let connection = self.connection.borrow();
        if connection.closed[self.side] {
            TransportState::Closed
        } else if !connection.connected || connection.closed[self.peer()] {
            TransportState::Disconnected
        } else {
            TransportState::Connected
        }
    }

    pub fn is_connected(&self) -> bool {
        self.state() == TransportState::Connected
    }

    pub fn is_closed(&self) -> bool {
        self.state() == TransportState::Closed
    }

    /// Append bytes to the peer's incoming stream. Write boundaries are not
    /// preserved by the receiving endpoint.
    pub fn send(&mut self, fragment: Fragment) -> Result<(), TransportError> {
        let mut connection = self.connection.borrow_mut();
        if connection.closed[self.side] {
            return Err(TransportError::TransportClosed);
        }
        if connection.remote_terminated[self.side] || connection.closed[self.peer()] {
            return Err(TransportError::RemoteTerminated);
        }
        if !connection.connected {
            return Err(TransportError::DisconnectedWhileSending);
        }
        connection.incoming[self.peer()].extend(fragment.0);
        Ok(())
    }

    /// Read at most `max_bytes` from the incoming stream. A read may be partial
    /// or coalesce bytes from multiple writes. Returns `None` when no bytes are
    /// available (or when `max_bytes` is zero).
    pub fn receive(&mut self, max_bytes: usize) -> Result<Option<Fragment>, TransportError> {
        let mut connection = self.connection.borrow_mut();
        if connection.closed[self.side] {
            return Err(TransportError::TransportClosed);
        }
        if connection.remote_terminated[self.side] || connection.closed[self.peer()] {
            return Err(TransportError::RemoteTerminated);
        }
        if !connection.connected {
            return Err(TransportError::DisconnectedWhileReceiving);
        }
        if max_bytes == 0 {
            return Ok(None);
        }
        let count = max_bytes.min(connection.incoming[self.side].len());
        if count == 0 {
            return Ok(None);
        }
        let bytes = connection.incoming[self.side].drain(..count).collect();
        Ok(Some(Fragment(bytes)))
    }

    /// Consume all currently available bytes as one read result. Bytes already
    /// returned by `receive` have been removed and cannot be returned again.
    pub fn drain(&mut self) -> Vec<Fragment> {
        let mut connection = self.connection.borrow_mut();
        let bytes: Vec<_> = connection.incoming[self.side].drain(..).collect();
        if bytes.is_empty() {
            Vec::new()
        } else {
            vec![Fragment(bytes)]
        }
    }

    /// Disconnect both endpoints and discard queued bytes in both directions.
    pub fn inject_disconnect(&mut self) {
        let mut connection = self.connection.borrow_mut();
        clear_connection(&mut connection);
        connection.connected = false;
        connection.remote_terminated = [false; 2];
    }

    /// Alias for a disconnect initiated by this endpoint.
    pub fn inject_local_disconnect(&mut self) {
        self.inject_disconnect();
    }

    /// Simulate a remote hard termination and discard both pending streams.
    pub fn inject_remote_termination(&mut self) {
        let mut connection = self.connection.borrow_mut();
        clear_connection(&mut connection);
        connection.connected = false;
        connection.remote_terminated = [false; 2];
        connection.remote_terminated[self.side] = true;
    }

    /// Re-establish the shared connection after a disconnect. Queued bytes from
    /// before the disconnect are discarded in both directions. If already
    /// connected, this is a no-op and preserves pending bytes.
    pub fn reconnect(&mut self) -> Result<(), TransportError> {
        let mut connection = self.connection.borrow_mut();
        if connection.closed[self.side] || connection.closed[self.peer()] {
            return Err(TransportError::TransportClosed);
        }
        if connection.connected {
            return Ok(());
        }
        clear_connection(&mut connection);
        connection.connected = true;
        connection.remote_terminated = [false; 2];
        Ok(())
    }

    /// Permanently close this endpoint and discard any queued bytes.
    pub fn close(&mut self) {
        let mut connection = self.connection.borrow_mut();
        clear_connection(&mut connection);
        connection.connected = false;
        connection.closed[self.side] = true;
    }
}

fn clear_connection(connection: &mut Connection) {
    for incoming in &mut connection.incoming {
        incoming.clear();
    }
}
