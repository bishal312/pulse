// app.rs stores application state
use crate::system::SystemMonitor;

#[derive(Debug)]
pub struct App {
    pub should_quite: bool,
    pub tick_count: u64,
    pub monitor: SystemMonitor,
}

impl App {
    pub fn new() -> Result<Self, sysinfo::Error> {
        Ok(Self {
            should_quite: false,
            tick_count: 0,
            monitor: SystemMonitor::new()?,
        })
    }

    pub fn quite(&mut self) {
        self.should_quite = true;
    }

    pub fn on_tick(&mut self) {
        self.tick_count = self.tick_count.saturating_add(1);
        self.monitor.refresh();
    }
}
