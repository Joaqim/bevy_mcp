use crate::brp::BrpClient;
use crate::error::BevyMcpError;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct TargetConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub struct TargetManager {
    targets: Arc<RwLock<HashMap<String, TargetConfig>>>,
    default: Arc<RwLock<String>>,
}

impl TargetManager {
    pub fn new(targets: Vec<(String, String, u16)>, default_name: Option<String>) -> Self {
        let mut map = HashMap::new();
        let mut first_name = None;

        for (name, host, port) in targets {
            if first_name.is_none() {
                first_name = Some(name.clone());
            }
            map.insert(name, TargetConfig { host, port });
        }

        let default = default_name
            .or(first_name)
            .unwrap_or_else(|| "default".to_string());

        Self {
            targets: Arc::new(RwLock::new(map)),
            default: Arc::new(RwLock::new(default)),
        }
    }

    pub async fn client_for(&self, name: Option<&str>) -> Result<BrpClient, BevyMcpError> {
        let targets = self.targets.read().await;
        let target_name = match name {
            Some(n) => n.to_string(),
            None => self.default.read().await.clone(),
        };

        let config = targets
            .get(&target_name)
            .ok_or_else(|| BevyMcpError::TargetNotFound(target_name))?;

        Ok(BrpClient::new(&config.host, config.port))
    }

    pub async fn add(&self, name: String, host: String, port: u16) {
        self.targets
            .write()
            .await
            .insert(name, TargetConfig { host, port });
    }

    pub async fn remove(&self, name: &str) -> bool {
        self.targets.write().await.remove(name).is_some()
    }

    pub async fn list(&self) -> Vec<(String, String, u16)> {
        let targets = self.targets.read().await;
        targets
            .iter()
            .map(|(name, config)| (name.clone(), config.host.clone(), config.port))
            .collect()
    }

    pub async fn set_default(&self, name: String) -> Result<(), BevyMcpError> {
        let targets = self.targets.read().await;
        if !targets.contains_key(&name) {
            return Err(BevyMcpError::TargetNotFound(name));
        }
        drop(targets);
        *self.default.write().await = name;
        Ok(())
    }

    pub async fn get_default(&self) -> String {
        self.default.read().await.clone()
    }
}
