use super::types::*;
use parking_lot::Mutex;
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;
use sysinfo::{System, SystemExt, ProcessExt, CpuExt};

pub struct MetricsCollector {
    system: Arc<Mutex<System>>,
    history: Arc<Mutex<VecDeque<MetricsSnapshot>>>,
    max_history: usize,
}

impl MetricsCollector {
    pub fn new() -> Self {
        Self {
            system: Arc::new(Mutex::new(System::new_all())),
            history: Arc::new(Mutex::new(VecDeque::with_capacity(3700))),
            max_history: 3600,
        }
    }

    pub fn snapshot(&self) -> MetricsSnapshot {
        let mut sys = self.system.lock();
        sys.refresh_all();
        std::thread::sleep(Duration::from_millis(100));
        sys.refresh_cpu();

        let cpu = self.collect_cpu(&sys);
        let ram = self.collect_ram(&sys);
        let gpu = self.collect_gpu();
        let disk = self.collect_disk(&sys);
        let network = self.collect_network();
        let processes = self.collect_processes(&sys);
        let temperatures = self.collect_temperatures();

        let snapshot = MetricsSnapshot {
            timestamp: chrono::Utc::now().timestamp(),
            cpu, ram, gpu, disk, network, processes, temperatures,
        };

        let mut history = self.history.lock();
        if history.len() >= self.max_history { history.pop_front(); }
        history.push_back(snapshot.clone());
        snapshot
    }

    pub fn get_history(&self, seconds: usize) -> Vec<MetricsSnapshot> {
        self.history.lock().iter().rev().take(seconds).cloned().collect()
    }

    pub fn get_current(&self) -> Option<MetricsSnapshot> {
        self.history.lock().back().cloned()
    }

    fn collect_cpu(&self, sys: &System) -> CpuMetrics {
        let cpus = sys.cpus();
        let per_core: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
        let total = if per_core.is_empty() { 0.0 } else { per_core.iter().sum::<f32>() / per_core.len() as f32 };
        let freq = cpus.first().map(|c| c.frequency()).unwrap_or(0);
        let max = cpus.first().map(|c| c.frequency()).unwrap_or(0);
        let throttling = total > 80.0 && max > 0 && freq < (max as f32 * 0.85) as u64;
        CpuMetrics {
            name: cpus.first().map(|c| c.brand().to_string()).unwrap_or_default(),
            usage_percent: total,
            per_core, frequency_mhz: freq, max_frequency_mhz: max,
            temperature_c: None, throttling, cores: cpus.len(),
        }
    }

    fn collect_ram(&self, sys: &System) -> RamMetrics {
        let total = sys.total_memory() / 1024 / 1024;
        let used = sys.used_memory() / 1024 / 1024;
        let available = sys.available_memory() / 1024 / 1024;
        RamMetrics {
            used_mb: used, total_mb: total, available_mb: available,
            percent: if total > 0 { (used as f32 / total as f32) * 100.0 } else { 0.0 },
            cached_mb: 0, swap_used_mb: sys.used_swap() / 1024 / 1024,
        }
    }

    fn collect_gpu(&self) -> GpuMetrics {
        GpuMetrics { name: "Unknown".into(), usage_percent: 0.0, memory_used_mb: 0, memory_total_mb: 0, temperature_c: None, driver_version: "".into() }
    }

    fn collect_disk(&self, sys: &System) -> DiskMetrics {
        let disks = sys.disks();
        let main = disks.first();
        DiskMetrics {
            read_mb_s: 0.0, write_mb_s: 0.0, queue_length: 0.0, avg_response_ms: 0.0, usage_percent: 0.0,
            is_ssd: main.map(|d| d.kind() == sysinfo::DiskKind::SSD).unwrap_or(false),
            name: main.map(|d| d.name().to_string_lossy().to_string()).unwrap_or_default(),
        }
    }

    fn collect_network(&self) -> NetworkMetrics {
        NetworkMetrics { download_kb_s: 0.0, upload_kb_s: 0.0, ping_ms: 0.0, adapter: "".into() }
    }

    fn collect_processes(&self, sys: &System) -> Vec<ProcessMetrics> {
        let mut procs: Vec<ProcessMetrics> = sys.processes().iter().map(|(pid, p)| ProcessMetrics {
            pid: pid.as_u32(), name: p.name().to_string(),
            cpu_percent: p.cpu_usage(), ram_mb: p.memory() / 1024 / 1024,
            disk_read_mb_s: 0.0, disk_write_mb_s: 0.0, is_foreground: false,
            category: super::analyzer::classify_process(&p.name()),
        }).collect();
        procs.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));
        procs.truncate(30);
        procs
    }

    fn collect_temperatures(&self) -> TempMetrics {
        TempMetrics { cpu: None, gpu: None, disk: None }
    }
}
