use serde_json::Value;
use sysinfo::{System, SystemExt, CpuExt};
use crate::errors::CryptojackerError;

pub struct SystemProfiler;

impl SystemProfiler {
    pub async fn get_system_info() -> Result<Value, CryptojackerError> {
        let mut sys = System::new_all();
        sys.refresh_all();

        let cpu_brand = sys.global_cpu_info().brand().to_string();
        let cpu_cores = sys.cpus().len();
        let total_memory = sys.total_memory();

        // Detect mining capabilities
        let mut mining_capabilities = Vec::new();

        // CPU mining capability (always available)
        mining_capabilities.push("CPU".to_string());

        // GPU detection (simplified - in real implementation would use more sophisticated detection)
        #[cfg(target_os = "windows")]
        {
            // Check for NVIDIA GPUs
            if std::process::Command::new("nvidia-smi")
                .output()
                .is_ok()
            {
                mining_capabilities.push("NVIDIA GPU".to_string());
            }

            // Check for AMD GPUs
            if std::process::Command::new("amd-smi")
                .output()
                .is_ok()
            {
                mining_capabilities.push("AMD GPU".to_string());
            }
        }

        #[cfg(target_os = "linux")]
        {
            // Similar checks for Linux
            mining_capabilities.push("GPU".to_string()); // Simplified
        }

        let system_info = serde_json::json!({
            "cpu": {
                "brand": cpu_brand,
                "cores": cpu_cores,
                "frequency": sys.global_cpu_info().frequency()
            },
            "memory": {
                "total": total_memory,
                "available": sys.available_memory()
            },
            "mining_capabilities": mining_capabilities,
            "platform": std::env::consts::OS
        });

        Ok(system_info)
    }
}