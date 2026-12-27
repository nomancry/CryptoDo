use serde_json::Value;
use crate::errors::CryptojackerError;

#[derive(Debug)]
pub struct ProfitOptimizer {
    config: crate::config::MinerConfig,
}

impl ProfitOptimizer {
    pub async fn new(config: crate::config::MinerConfig) -> Result<Self, CryptojackerError> {
        Ok(Self { config })
    }

    pub async fn calculate_best_pool(&self, system_info: &Value) -> Result<Value, CryptojackerError> {
        // Get profitability data from mining calculator APIs
        // This is simplified - in real implementation would query multiple APIs

        let mining_capabilities = system_info["mining_capabilities"]
            .as_array()
            .ok_or_else(|| CryptojackerError::ConfigError("Invalid mining capabilities".to_string()))?;

        let has_gpu = mining_capabilities.iter().any(|cap| cap.as_str().unwrap_or("").contains("GPU"));

        // Simple algorithm selection based on hardware
        let pools = self.config.pools();
        let best_pool = if has_gpu {
            // Prefer GPU algorithms
            pools.iter()
                .find(|p| p.algo == "ethash")
                .unwrap_or(&pools[0])
        } else {
            // CPU mining
            pools.iter()
                .find(|p| p.algo == "rx/0")
                .unwrap_or(&pools[0])
        };

        // Convert to JSON value
        let pool_json = serde_json::json!({
            "algo": best_pool.algo,
            "url": best_pool.url,
            "wallet": best_pool.wallet,
            "password": best_pool.password,
            "rig_id": best_pool.rig_id,
            "nicehash": best_pool.nicehash
        });

        Ok(pool_json)
    }

    pub async fn should_switch(&self) -> Result<bool, CryptojackerError> {
        // Check if current profitability has changed significantly
        // Simplified implementation - in real version would compare current vs potential earnings

        // For now, switch every few hours (simplified)
        use std::time::{SystemTime, UNIX_EPOCH};
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Ok(now % 3600 == 0) // Switch every hour
    }
}