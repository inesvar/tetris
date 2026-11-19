#[derive(PartialEq, Debug, Default)]
pub enum PlayerConfig {
    #[default]
    Local,
    TwoLocal,
    TwoRemote {
        is_host: bool,
        remote_addr: String,
    },
    Viewer,
}

impl PlayerConfig {
    pub fn is_remote(&self) -> bool {
        matches!(
            self,
            PlayerConfig::TwoRemote {
                is_host: _,
                remote_addr: _,
            } | PlayerConfig::Viewer
        )
    }

    pub fn is_multiplayer(&self) -> bool {
        matches!(
            self,
            PlayerConfig::TwoRemote {
                is_host: _,
                remote_addr: _,
            } | PlayerConfig::TwoLocal
        )
    }

    pub fn nb_players(&self) -> usize {
        match self {
            PlayerConfig::Local => 1,
            PlayerConfig::TwoLocal => 2,
            PlayerConfig::Viewer => 1,
            PlayerConfig::TwoRemote {
                is_host: _,
                remote_addr: _,
            } => 2,
        }
    }
}
