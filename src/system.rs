// system.rs will be rusponsible for collecting system information.
// keeping collection seprate from rendering makes pulse easier to maintain as it grows.

use sysinfo::{Cpu, CpuRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory: u64,
}

#[derive(Debug)]
pub struct SystemMonitor {
    system: System,

    pub os_name: String,
    pub kernel_version: String,
    pub hostname: String,
    pub uptime_seconds: u64,
    // pub cpu_brand: String,
}

impl SystemMonitor {
    pub fn new() -> Result<Self, sysinfo::Error> {
        // create one presistent system instance.
        let mut system = System::new()?;

        // load cpu information and memory information.
        system.refresh_cpu_list(CpuRefreshKind::everything());
        system.refresh_memory();

        // First cpu measurement. THe next measurement will be
        // more accurate because CPU usage is calculated over time.
        system.refresh_cpu_usage();

        // let cpu_brand = system
        //     .cpus()
        //     .first()
        //     .map(|cpu| cpu.brand().to_string())
        //     .unwrap_or_else(|| "Unknown CPU".to_string());

        Ok(Self {
            system,
            os_name: System::name().unwrap_or_else(|_| "Unknown OS".to_string()),
            kernel_version: System::kernel_version()
                .unwrap_or_else(|_| "Unknown Kernel version".to_string()),
            hostname: System::host_name().unwrap_or_else(|_| "Unknown Hostname".to_string()),
            uptime_seconds: System::uptime().unwrap_or(0),
            // cpu_brand,
        })
    }

    pub fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        // self.system.free_memory();
        self.system.refresh_memory();
        self.refresh_processes();

        self.uptime_seconds = System::uptime().unwrap_or(self.uptime_seconds);
    }

    pub fn cpu_usage(&self) -> f32 {
        self.system.global_cpu_usage()
    }

    pub fn cpus(&self) -> &[Cpu] {
        self.system.cpus()
    }

    // pub fn cpu_frequency(&self) -> u64 {
    //     self.system
    //         .cpus()
    //         .first()
    //         .map(|cpu| cpu.frequency())
    //         .unwrap_or(0)
    // }

    pub fn total_memory(&self) -> u64 {
        self.system.total_memory()
    }

    pub fn used_memory(&self) -> u64 {
        self.system.used_memory()
    }

    // pub fn available_memory(&self) -> u64 {
    //     self.system.available_memory()
    // }

    pub fn memory_usage(&self) -> f64 {
        let total = self.total_memory();

        if total == 0 {
            return 0.0;
        }

        self.used_memory() as f64 / total as f64
    }

    pub fn refresh_processes(&mut self) {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .without_tasks(), // this avoids unnecessary task collection on linux.
        );
    }

    pub fn process_list(&self) -> Vec<ProcessInfo> {
        self.system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().into_owned(),
                cpu_usage: process.cpu_usage(),
                memory: process.memory(),
            })
            .collect()
    }

    pub fn kill_process(&self, pid: u32) -> Result<bool, String> {
        let pid = Pid::from(pid as usize);

        let process = self
            .system
            .process(pid)
            .ok_or_else(|| format!("Process {pid} no longer exists"))?;

        Ok(process.kill())
    }
}
