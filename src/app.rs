// app.rs stores application state

#[derive(Debug, Default)]
pub struct App {
    pub should_quite: bool,
    pub tick_count: u64,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn quite(&mut self) {
        self.should_quite = true;
    }

    pub fn on_tick(&mut self) {
        self.tick_count = self.tick_count.saturating_add(1);
    }
}

