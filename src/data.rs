use anyhow::{anyhow, Result};
use detee_shared::pb_types::shared::Container as ContainerConfig;
use detee_shared::pb_types::shared::Resource as ResourceConfig;

use crate::container::delete_enclave;
use crate::container::deploy_enclave;

#[derive(Debug, Default)]
pub struct DaemonState {
    pub containers: Vec<Container>,
}

#[derive(Debug, Default)]
pub struct Container {
    pub uuid: String,
    pub name: String,
    pub package_path: String,
    pub status: String,
    pub admin: String,
    pub container_resource: ResourceConfig,
    pub mapped_ports: Vec<(u16, u16)>,
}

impl DaemonState {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn create_new_container(
        &mut self,
        req_data: ContainerConfig,
        unarchive_dir: String,
    ) -> Result<Vec<(u16, u16)>, Box<dyn std::error::Error>> {
        let publishing_ports = req_data.resource.clone().unwrap().port;
        let uuid = req_data.uuid.unwrap_or_default().uuid;
        let container_name = format!("dtpm-{uuid}");
        let mapped_ports =
            deploy_enclave(&unarchive_dir, container_name.clone(), publishing_ports).await?;

        let container = Container {
            uuid,
            name: container_name,
            package_path: unarchive_dir,
            status: "running".to_string(),
            admin: req_data.admin_pubkey,
            container_resource: req_data.resource.unwrap(),
            mapped_ports: mapped_ports.clone(),
        };

        self.containers.push(container);

        Ok(mapped_ports)
    }

    pub async fn delete_container(
        &mut self,
        admin_pubkey: String,
        container_uuid: String,
    ) -> Result<()> {
        let Some(container_position) = self
            .containers
            .iter()
            .position(|c| c.uuid == container_uuid)
        else {
            println!("Container \"{container_uuid}\" not found");
            return Err(anyhow!("Container not found"));
        };

        let container = &self.containers[container_position];

        if container.admin != admin_pubkey {
            return Err(anyhow!("Unauthorized"));
        }

        let container_name = format!("dtpm-{}", container.uuid);
        delete_enclave(container_name)?;

        self.containers.remove(container_position);

        Ok(())
    }
}
