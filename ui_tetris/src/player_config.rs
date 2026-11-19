#[derive(PartialEq, Debug, Default)]
pub enum PlayerConfig {
    #[default]
    Local,
    TwoLocal,
    TwoRemote,
    Viewer,
}

impl PlayerConfig {
    pub fn is_remote(&self) -> bool {
        matches!(self, PlayerConfig::TwoRemote | PlayerConfig::Viewer)
    }

    pub fn is_multiplayer(&self) -> bool {
        matches!(self, PlayerConfig::TwoRemote | PlayerConfig::TwoLocal)
    }

    pub fn nb_players(&self) -> usize {
        match self {
            PlayerConfig::Local => 1,
            PlayerConfig::TwoLocal => 2,
            PlayerConfig::Viewer => 1,
            PlayerConfig::TwoRemote => 2,
        }
    }
}
