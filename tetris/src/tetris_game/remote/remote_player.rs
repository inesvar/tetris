use super::InboundMessage;
use crate::{game_flow_change::GameFlowChange, once};
use core_tetris::{TetrisPlayer, TetrisPlayerConfiguration};
use rand::SeedableRng;
use rand_pcg::Pcg32;
use serde::Deserialize;
use std::{
    net::TcpListener,
    sync::{Arc, Mutex, MutexGuard},
    thread,
};

pub struct RemotePlayer {
    screen: Arc<Mutex<TetrisPlayer>>,
    last_message: Arc<Mutex<Option<InboundMessage>>>, // TODO: why not queue ? messages could be lost...
    garbage_to_send: Arc<Mutex<u32>>,
}

impl RemotePlayer {
    pub fn new() -> Self {
        let mut rng = Pcg32::seed_from_u64(0);
        let arc = Arc::new(Mutex::new(TetrisPlayer::default(
            &mut rng,
            TetrisPlayerConfiguration::default(),
        )));
        RemotePlayer {
            screen: arc,
            last_message: Arc::new(Mutex::new(Some(InboundMessage::GameFlowChange(
                GameFlowChange::GameOver,
            )))),
            garbage_to_send: Arc::new(Mutex::new(0)),
        }
    }

    pub fn listen(&self, local_addr: &str) {
        // building a second RemotePlayer that points to the same pointees than self
        // this is necessary because self can't be moved out to another thread
        let screen = Arc::clone(&self.screen);
        let game_flow_message = Arc::clone(&self.last_message);
        let garbage_to_send = Arc::clone(&self.garbage_to_send);
        let self_for_listener = RemotePlayer {
            screen,
            last_message: game_flow_message,
            garbage_to_send,
        };
        // creating a listener in a separate thread
        let listener = TcpListener::bind(local_addr).unwrap();
        thread::spawn(move || {
            // for each incoming message
            for stream in listener.incoming() {
                let stream = stream.unwrap();
                let mut de = serde_cbor::Deserializer::from_reader(stream);

                while let Ok(message) = InboundMessage::deserialize(&mut de) {
                    once!("unwrapped from packet from remote");
                    match message {
                        InboundMessage::TetrisPlayer((new_screen, garbage_to_send)) => {
                            self_for_listener.update_screen(new_screen, garbage_to_send)
                        }
                        InboundMessage::Kill => {
                            break;
                        }
                        message => {
                            self_for_listener.update_last_message(message);
                        }
                    }
                }
            }
            println!("thread over");
        });
    }

    pub fn get_garbage_to_send(&mut self) -> u32 {
        {
            let mut garbage = self.garbage_to_send.lock().unwrap();
            let g = *garbage;
            *garbage = 0;
            g
        }
    }

    /// Updates the remote player with the new_screen received.
    fn update_screen(&self, new_screen: TetrisPlayer, garbage_to_send: u32) {
        {
            let mut local_screen = self.screen.lock().unwrap();
            *local_screen = new_screen;
        }
        {
            let mut garbage = self.garbage_to_send.lock().unwrap();
            debug_assert_eq!(*garbage, 0);
            *garbage += garbage_to_send;
        }
    }

    /// Updates the remote player with the game flow new message received.
    fn update_last_message(&self, message: InboundMessage) {
        {
            let mut last_message = self.last_message.lock().unwrap();
            println!("game flow change from {:?} to {:?}", *last_message, message);
            *last_message = Some(message);
        }
    }

    /// Returns the game_flow_message and resets it
    pub(crate) fn get_last_message(&self) -> Option<InboundMessage> {
        let mut last_message = None;
        {
            std::mem::swap(&mut last_message, &mut self.last_message.lock().unwrap());
        }
        if last_message.is_some() {
            println!("{last_message:?} was read");
        }
        last_message
    }

    pub(in crate::tetris_game) fn get_player(&self) -> MutexGuard<'_, TetrisPlayer> {
        self.screen.lock().unwrap()
    }

    pub(in crate::tetris_game) fn score(&self) -> u32 {
        {
            let player = self.get_player();
            player.score()
        }
    }
}
