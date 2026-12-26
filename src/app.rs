// app.rs stores application state
use crate::system::{ProcessInfo, SystemMonitor};
use std::collections::VecDeque;
use sysinfo::Pid;

const CPU_HISTORY_LIMIT: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppView {
    Dashboard,
    Processes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessSort {
    Cpu,
    Memory,
    Name,
    Pid,
}

impl ProcessSort {
    pub fn next(self) -> Self {
        match self {
            Self::Cpu => Self::Memory,
            Self::Memory => Self::Name,
            Self::Name => Self::Pid,
            Self::Pid => Self::Cpu,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Memory => "MEMORY",
            Self::Name => "NAME",
            Self::Pid => "PID",
        }
    }
}

#[derive(Debug)]
pub struct App {
    pub should_quite: bool,
    pub tick_count: u64,
    pub monitor: SystemMonitor,
    pub cpu_history: VecDeque<f64>,
}

impl App {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let monitor = SystemMonitor::new()?;
        let mut cpu_history = VecDeque::with_capacity(CPU_HISTORY_LIMIT);
        cpu_history.push_back(monitor.cpu_usage() as f64);
        Ok(Self {
            should_quite: false,
            tick_count: 0,
            monitor,
            cpu_history,
        })
    }

    pub fn quite(&mut self) {
        self.should_quite = true;
    }

    pub fn on_tick(&mut self) {
        self.tick_count = self.tick_count.saturating_add(1);

        // collect the latest system measurements.
        self.monitor.refresh();

        // store the latest cpu reading.
        self.cpu_history.push_back(self.monitor.cpu_usage() as f64);

        // keep only the most recent 60 readings.
        if self.cpu_history.len() > CPU_HISTORY_LIMIT {
            self.cpu_history.pop_front();
        }
    }
}
