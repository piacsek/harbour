use super::App;
use crate::card;

impl App {
    pub(super) fn jump(&mut self, index: usize) {
        if index >= self.sessions.len() {
            return;
        }
        let side = self.side_by_side;
        self.select(index);
        let warning = self.focus_or_start();
        if side {
            self.stay_side();
        }
        self.warn(warning);
    }

    pub(super) fn jump_to(&mut self, position: usize) {
        self.jump(card::reached(position, self.sessions.len()));
    }
}
