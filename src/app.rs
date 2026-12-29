// app.rs stores application state
use crate::system::{ProcessInfo, SystemMonitor};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

const CPU_HISTORY_LIMIT: usize = 60;
const NETWORK_HISTORY_LIMIT: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppView {
    Dashboard,
    Processes,
    Disks,
    Network,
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

    pub view: AppView,
    pub processes: Vec<ProcessInfo>,
    pub selected_index: usize,
    pub sort_by: ProcessSort,

    pub search_query: String,
    pub is_searching: bool,

    pub pending_kill_pid: Option<u32>,
    pub status_message: Option<String>,

    pub network_history: VecDeque<(f64, f64)>,
    pub last_disk_refresh: Instant,
}

impl App {
    pub fn new() -> Result<Self, sysinfo::Error> {
        let monitor = SystemMonitor::new()?;
        let mut cpu_history = VecDeque::with_capacity(CPU_HISTORY_LIMIT);
        cpu_history.push_back(monitor.cpu_usage() as f64);
        let processes = monitor.process_list();
        Ok(Self {
            should_quite: false,
            tick_count: 0,
            monitor,
            cpu_history,

            view: AppView::Dashboard,
            processes,
            selected_index: 0,
            sort_by: ProcessSort::Cpu,

            search_query: String::new(),
            is_searching: false,

            pending_kill_pid: None,
            status_message: None,

            network_history: VecDeque::with_capacity(NETWORK_HISTORY_LIMIT),
            last_disk_refresh: Instant::now(),
        })
    }

    pub fn quite(&mut self) {
        self.should_quite = true;
    }

    pub fn on_tick(&mut self) {
        self.tick_count = self.tick_count.saturating_add(1);

        // collect the latest system measurements.
        self.monitor.refresh();

        // Refresh disk capacity every 10 seconds.
        if self.last_disk_refresh.elapsed() >= Duration::from_secs(10) {
            self.monitor.refresh_disk();
            self.last_disk_refresh = Instant::now();
        }

        // Network history: download and upload bytes per second.
        self.network_history
            .push_back((self.monitor.download_speed, self.monitor.upload_speed));

        if self.network_history.len() > NETWORK_HISTORY_LIMIT {
            self.network_history.pop_front();
        }

        // store the latest cpu reading.
        self.cpu_history.push_back(self.monitor.cpu_usage() as f64);

        // keep only the most recent 60 readings.
        if self.cpu_history.len() > CPU_HISTORY_LIMIT {
            self.cpu_history.pop_front();
        }

        self.processes = self.monitor.process_list();

        let count = self.visible_process().len();

        if count == 0 {
            self.selected_index = 0;
        } else {
            self.selected_index = self.selected_index.min(count - 1);
        }
    }

    pub fn visible_process(&self) -> Vec<&ProcessInfo> {
        let query = self.search_query.to_lowercase();

        let mut processes: Vec<&ProcessInfo> = self
            .processes
            .iter()
            .filter(|process| {
                query.is_empty()
                    || process.name.to_lowercase().contains(&query)
                    || process.pid.to_string().contains(&query)
            })
            .collect();

        match self.sort_by {
            ProcessSort::Cpu => {
                processes.sort_by(|a, b| b.cpu_usage.total_cmp(&a.cpu_usage));
            }
            ProcessSort::Memory => {
                processes.sort_by_key(|b| std::cmp::Reverse(b.memory));
            }
            ProcessSort::Name => {
                processes.sort_by_key(|a| a.name.to_lowercase());
            }
            ProcessSort::Pid => {
                processes.sort_by_key(|process| process.pid);
            }
        }

        processes
    }

    pub fn move_section(&mut self, offset: isize) {
        let count = self.visible_process().len();

        if count == 0 {
            self.selected_index = 0;
            return;
        }

        let next = self.selected_index as isize + offset;

        self.selected_index = next.clamp(0, count as isize - 1) as usize;
    }

    pub fn selected_pid(&self) -> Option<u32> {
        self.visible_process()
            .get(self.selected_index)
            .map(|process| process.pid)
    }

    pub fn update_search(&mut self, character: char) {
        self.search_query.push(character);
        self.selected_index = 0;
    }

    pub fn cycle_sort(&mut self) {
        self.sort_by = self.sort_by.next();
        self.selected_index = 0;
    }

    pub fn remove_search_character(&mut self) {
        self.search_query.pop();
        self.selected_index = 0;
    }

    pub fn clear_search(&mut self) {
        self.search_query.clear();
        self.is_searching = false;
        self.selected_index = 0;
    }

    pub fn request_termination(&mut self) {
        if let Some(pid) = self.selected_pid() {
            self.pending_kill_pid = Some(pid);
        } else {
            self.status_message = Some("No process selected".to_string());
        }
    }

    pub fn confirm_termination(&mut self) {
        let Some(pid) = self.pending_kill_pid.take() else {
            return;
        };

        match self.monitor.kill_process(pid) {
            Ok(true) => {
                self.status_message = Some(format!("Termination signal sent to PID {pid}"));
            }
            Ok(false) => {
                self.status_message =
                    Some(format!("Could not terminate PID {pid}. Check permissions."));
            }

            Err(error) => {
                self.status_message = Some(error);
            }
        }
    }
    pub fn cancel_termination(&mut self) {
        self.pending_kill_pid = None;
    }
}
