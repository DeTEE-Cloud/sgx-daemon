use anyhow::Result;

use detee_shared::pb_types::shared::Container as ContainerConfig;
use detee_shared::pb_types::shared::Resource as ResourceConfig;

use crate::package::deploy_enclave;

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
        ip: String,
        req_data: ContainerConfig,
        unarchive_dir: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let publishing_ports = req_data.resource.clone().unwrap().port;

        let mapped_ports = deploy_enclave(&unarchive_dir, publishing_ports).await?;

        let container = Container {
            uuid: req_data.uuid.unwrap_or_default().uuid,
            name: "".to_string(),
            package_path: unarchive_dir,
            status: "running".to_string(),
            admin: ip,
            container_resource: req_data.resource.unwrap(),
            mapped_ports,
        };

        self.containers.push(container);

        Ok(())
    }
}
