use core_tetris::{TetrisCommand, TetrisInputKey};
use std::collections::HashMap;
use ui_tetris::Keybindings;

#[derive(Debug)]
pub(super) struct KeyLookup<K: TetrisInputKey>(HashMap<K, TetrisCommand>);

impl<K: TetrisInputKey> KeyLookup<K> {
    pub(super) fn new(hashmap: HashMap<K, TetrisCommand>) -> Self {
        Self(hashmap)
    }

    pub(super) fn get_command(&self, key: &K) -> Option<TetrisCommand> {
        self.0.get(key).copied()
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (&K, &TetrisCommand)> {
        self.0.iter()
    }
}

impl<K: TetrisInputKey> From<&Keybindings<K>> for KeyLookup<K> {
    fn from(keybindings: &Keybindings<K>) -> Self {
        let mut lookup = HashMap::new();
        for (command, keys) in keybindings.iter() {
            for key in keys {
                lookup.insert(*key, *command);
            }
        }

        Self::new(lookup)
    }
}

impl<K: TetrisInputKey> From<&KeyLookup<K>> for Keybindings<K> {
    fn from(key_lookup: &KeyLookup<K>) -> Keybindings<K> {
        let mut keybindings: HashMap<TetrisCommand, Vec<K>> = HashMap::new();
        for (key, command) in key_lookup.iter() {
            keybindings.entry(*command).or_default().push(*key)
        }

        Keybindings::<K>::new(keybindings)
    }
}
