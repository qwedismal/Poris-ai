use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    pub timestamp: i64,
    pub cpu: CpuMetrics,
    pub ram: RamMetrics,
    pub gpu: GpuMetrics,
    pub disk: DiskMetrics,
    pub network: NetworkMetrics,
    pub processes: Vec<ProcessMetrics>,
    pub temperatures: TempMetrics,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct CpuMetrics {
    pub name: String,
    pub usage_percent: f32,
    pub per_core: Vec<f32>,
    pub frequency_mhz: u64,
    pub max_frequency_mhz: u64,
    pub temperature_c: Option<f32>,
    pub throttling: bool,
    pub cores: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct RamMetrics {
    pub used_mb: u64,
    pub total_mb: u64,
    pub available_mb: u64,
    pub percent: f32,
    pub cached_mb: u64,
    pub swap_used_mb: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct GpuMetrics {
    pub name: String,
    pub usage_percent: f32,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub temperature_c: Option<f32>,
    pub driver_version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DiskMetrics {
    pub read_mb_s: f32,
    pub write_mb_s: f32,
    pub queue_length: f32,
    pub avg_response_ms: f32,
    pub usage_percent: f32,
    pub is_ssd: bool,
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct NetworkMetrics {
    pub download_kb_s: f32,
    pub upload_kb_s: f32,
    pub ping_ms: f32,
    pub adapter: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessMetrics {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub ram_mb: u64,
    pub disk_read_mb_s: f32,
    pub disk_write_mb_s: f32,
    pub is_foreground: bool,
    pub category: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct TempMetrics {
    pub cpu: Option<f32>,
    pub gpu: Option<f32>,
    pub disk: Option<f32>,
}
