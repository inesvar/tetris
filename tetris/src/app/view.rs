/// View state indicates what is on screen.
#[derive(Debug, PartialEq, Default)]
pub enum ViewState {
    #[default]
    MainMenu,
    Settings,
    JoinRoom,
    CreateRoom,
    Game,
}
