use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::global::IP_INFO;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostConfig {
    pub brain_url: String,
    #[serde(default = "retrieve_node_ip")]
    pub host_ip_address: String,
    pub operator_wallet: String,
    pub max_cores_per_app: u32,
    pub max_memory_mb_per_app: u32,
    pub max_vcpu_reservation: u32,
    pub max_mem_reservation_mb: u32,
    pub max_disk_reservation_mb: u32,
    pub max_ports_per_app: u32,
    // price per unit per minute
    pub price: u64,

    #[serde(default = "default_reserved_no_of_port")]
    pub reserved_no_of_port: u32,

    pub delete_archive: bool,
}

fn default_reserved_no_of_port() -> u32 {
    16
}

fn retrieve_node_ip() -> String {
    IP_INFO.ip.clone()
}

impl HostConfig {
    pub fn load_from_disk(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = serde_yml::from_str(&content)?;
        // TODO: validate all the resource are available in node

        Ok(config)
    }
}
