// system.rs will be rusponsible for collecting system information.
// keeping collection seprate from rendering makes pulse easier to maintain as it grows.

use sysinfo::{Cpu, CpuRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use std::time::Instant;
use sysinfo::{Disks, Networks};

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_space: u64,
    pub available_space: u64,
    pub is_removable: bool,
}

impl DiskInfo {
    pub fn used_space(&self) -> u64 {
        self.total_space.saturating_sub(self.available_space)
    }

    pub fn usage_ratio(&self) -> f64 {
        if self.total_space == 0 {
            return 0.0;
        }

        self.used_space() as f64 / self.total_space as f64
    }
}

#[derive(Debug, Clone)]
pub struct NetworkInfo {
    pub name: String,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
    pub total_received: u64,
    pub total_transmitted: u64,
}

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
    pub disks: Disks,
    pub networks: Networks,

    pub disk_info: Vec<DiskInfo>,
    pub network_info: Vec<NetworkInfo>,

    pub download_speed: f64,
    pub upload_speed: f64,

    pub last_network_refresh: Instant,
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

        let disks = Disks::new_with_refreshed_list()?;
        let networks = Networks::new_with_refreshed_list()?;

        let mut monitor = Self {
            system,
            os_name: System::name().unwrap_or_else(|_| "Unknown OS".to_string()),
            kernel_version: System::kernel_version()
                .unwrap_or_else(|_| "Unknown Kernel version".to_string()),
            hostname: System::host_name().unwrap_or_else(|_| "Unknown Hostname".to_string()),
            uptime_seconds: System::uptime().unwrap_or(0),
            // cpu_brand,
            disks,
            networks,

            disk_info: Vec::new(),
            network_info: Vec::new(),

            download_speed: 0.0,
            upload_speed: 0.0,

            last_network_refresh: Instant::now(),
        };

        monitor.refresh_disk();
        monitor.refresh_networks();

        Ok(monitor)
    }

    pub fn refresh_disk(&mut self) {
        self.disks.refresh(true);

        self.disk_info = self
            .disks
            .iter()
            .map(|disk| DiskInfo {
                name: disk.name().to_string_lossy().into_owned(),
                mount_point: disk.mount_point().display().to_string(),
                file_system: disk.file_system().to_string_lossy().into_owned(),
                total_space: disk.total_space(),
                available_space: disk.available_space(),
                is_removable: disk.is_removable(),
            })
            .collect();
    }

    pub fn refresh_networks(&mut self) {
        let elapsed = self.last_network_refresh.elapsed().as_secs_f64();

        self.networks.refresh(true);

        let mut received = 0_u64;
        let mut transmitted = 0_u64;

        self.network_info = self
            .networks
            .iter()
            .map(|(name, data)| {
                received = received.saturating_add(data.received());
                transmitted = transmitted.saturating_add(data.transmitted());

                NetworkInfo {
                    name: name.to_string_lossy().into_owned(),
                    received_bytes: data.received(),
                    transmitted_bytes: data.transmitted(),
                    total_received: data.total_received(),
                    total_transmitted: data.total_transmitted(),
                }
            })
            .collect();

        if elapsed > 0.0 {
            self.download_speed = received as f64 / elapsed;
            self.upload_speed = transmitted as f64 / elapsed;
        }

        self.last_network_refresh = Instant::now();
    }

    pub fn refresh(&mut self) {
        self.system.refresh_cpu_usage();
        // self.system.free_memory();
        self.system.refresh_memory();
        self.refresh_processes();

        self.refresh_networks();
        // self.refresh_disk();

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

#[cfg(test)]
mod tests {
    use super::DiskInfo;

    fn sample_disk(total: u64, available: u64) -> DiskInfo {
        DiskInfo {
            name: "Test Disk".to_string(),
            mount_point: "/".to_string(),
            file_system: "ext4".to_string(),
            total_space: total,
            available_space: available,
            is_removable: false,
        }
    }

    #[test]
    fn calculates_used_space() {
        let disk = sample_disk(1_000, 400);

        assert_eq!(disk.used_space(), 600);
    }

    #[test]
    fn calculates_usage_ratio() {
        let disk = sample_disk(1_000, 250);

        assert!((disk.usage_ratio() - 0.75).abs() < f64::EPSILON);
    }

    #[test]
    fn handles_zero_capacity() {
        let disk = sample_disk(0, 0);

        assert_eq!(disk.usage_ratio(), 0.0);
    }

    #[test]
    fn prevents_underflow_when_available_exceeds_total() {
        let disk = sample_disk(500, 800);

        assert_eq!(disk.used_space(), 0);
    }
}
