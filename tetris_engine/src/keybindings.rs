use core_tetris::TetrisCommand;
use core_tetris::TetrisInputKey;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Keybindings<K: TetrisInputKey>(HashMap<TetrisCommand, Vec<K>>);

impl<K: TetrisInputKey> Keybindings<K> {
    pub fn new<F>(values: F) -> Self
    where
        HashMap<TetrisCommand, Vec<K>>: From<F>,
    {
        Self(HashMap::from(values))
    }

    pub fn set_keys(&mut self, key_type: TetrisCommand, new_keys: Vec<K>) {
        self.0.insert(key_type, new_keys);
    }

    pub fn get_keys(&self, key_type: TetrisCommand) -> &[K] {
        self.0.get(&key_type).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&TetrisCommand, &Vec<K>)> {
        self.0.iter()
    }
}

impl<K: TetrisInputKey> Default for Keybindings<K> {
    fn default() -> Self {
        Self(HashMap::<TetrisCommand, Vec<K>>::default())
    }
}
