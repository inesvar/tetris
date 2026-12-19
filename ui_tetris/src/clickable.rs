use render_tetris::Position;

pub(super) trait Clickable: Bounded {
    fn handle_left_click(&mut self, cursor_position: Position);
    fn handle_left_click_release(&mut self, cursor_position: Position);
    fn is_focused(&self) -> bool;
}

pub(super) trait Bounded {
    fn contains(&self, pos: Position) -> bool;
}
