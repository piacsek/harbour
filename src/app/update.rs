use super::App;
use crate::update::Update;

impl App {
    pub fn with_update(mut self, update: Update) -> App {
        self.update = update;
        self
    }
}
