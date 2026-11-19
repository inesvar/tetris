use crate::{game_flow_change::GameFlowChange, tetris_game::OutboundMessage};
use local_ip_address::local_ip;
use std::cell::RefCell;
use std::net::TcpStream;
use ui_tetris::{GUEST_PORT, HOST_PORT};

#[derive(Default)]
pub(super) struct NetworkManager {
    is_host: bool,
    tcp_stream: RefCell<Option<TcpStream>>,
    is_synchronized: bool,
    remote_ip: String,
}

impl NetworkManager {
    pub(super) fn kill_previous_listener(&self) {
        let server: String = if self.is_host {
            local_ip().unwrap().to_string() + HOST_PORT
        } else {
            local_ip().unwrap().to_string() + GUEST_PORT
        };

        if let Ok(stream) = TcpStream::connect(server) {
            serde_cbor::to_writer::<TcpStream, OutboundMessage>(stream, &OutboundMessage::Kill)
                .unwrap();
        }
    }

    pub(super) fn new(is_host: bool, remote_ip: String) -> Self {
        let tcp_stream = RefCell::new(Some(
            TcpStream::connect(&remote_ip).expect("Couldn't open tcp stream !"),
        ));
        Self {
            is_host,
            tcp_stream,
            is_synchronized: false,
            remote_ip,
        }
    }

    pub(super) fn get_local_host_ip(&self) -> String {
        local_ip().unwrap().to_string() + HOST_PORT
    }

    pub(super) fn get_local_ip(&self) -> String {
        if self.is_host {
            local_ip().unwrap().to_string() + HOST_PORT
        } else {
            local_ip().unwrap().to_string() + GUEST_PORT
        }
    }

    pub(super) fn send_message(&self, message: OutboundMessage) {
        // Try existing connection.
        if let Some(stream) = self.tcp_stream.borrow().as_ref() {
            if serde_cbor::to_writer(stream, &message).is_ok() {
                return;
            }

            println!("Existing connection died.");
        }

        match TcpStream::connect(&self.remote_ip) {
            Ok(stream) => {
                println!("Reconnected.");
                *self.tcp_stream.borrow_mut() = Some(stream);

                if let Some(stream) = self.tcp_stream.borrow().as_ref() {
                    let _ = serde_cbor::to_writer(stream, &message);
                }
            }
            Err(e) => {
                println!("Reconnect failed: {:?}", e);
            }
        }
    }

    pub(super) fn set_is_synchronized(&mut self) {
        self.is_synchronized = true;
    }

    pub(super) fn set_game_over(&mut self) {
        self.send_message(OutboundMessage::GameFlowChange(GameFlowChange::GameOver));
        self.is_synchronized = false;
    }

    pub(super) fn is_host(&self) -> bool {
        self.is_host
    }

    pub(super) fn is_synchronized(&self) -> bool {
        self.is_synchronized
    }
}
