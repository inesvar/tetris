use graphics::math::Scalar;
use render_tetris::Position;

pub(super) trait Clickable: Bounded {
    fn handle_left_click(&mut self, cursor_position: &[Scalar; 2]);
    fn handle_left_click_release(&mut self);
    fn is_focused(&self) -> bool;
}

pub(super) trait Bounded {
    fn contains(&self, pos: Position) -> bool;
}
