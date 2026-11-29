use sysinfo::{MINIMUM_CPU_UPDATE_INTERVAL, Networks, System};

pub struct SystemData {
    pub sys: System,
    pub networks: Networks,
    pub hostname: String,
    pub os_name: String,
    pub kernel_version: String,
    pub cpu_brand: String,
    pub total_memory_gb: f64,
}

impl SystemData {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        std::thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
        sys.refresh_cpu_usage();

        let hostname = System::host_name().unwrap_or_else(|| "Unknown".to_string());
        let os_name = System::long_os_version().unwrap_or_else(|| "Unknown".to_string());
        let kernel_version = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());
        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        let total_memory_gb = sys.total_memory() as f64 / 1_073_741_824.0;

        Self {
            sys,
            networks: Networks::new_with_refreshed_list(),
            hostname,
            os_name,
            kernel_version,
            cpu_brand,
            total_memory_gb,
        }
    }

    pub fn refresh(&mut self) {
        self.sys.refresh_all();
        self.networks.refresh(true);
    }

    pub fn uptime_string() -> String {
        let secs = System::uptime();
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        format!("{}h {}m {}s", h, m, s)
    }

    pub fn network_io(&self) -> (u64, u64) {
        let rx: u64 = self.networks.iter().map(|(_, n)| n.received()).sum();
        let tx: u64 = self.networks.iter().map(|(_, n)| n.transmitted()).sum();
        (rx, tx)
    }
}
