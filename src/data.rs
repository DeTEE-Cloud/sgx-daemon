use anyhow::{anyhow, Result};
use detee_shared::types::brain::AppDeployConfig;
use detee_shared::types::brain::Resource as ResourceConfig;
use std::collections::HashSet;
use std::fs::File;
use std::io::Write;

use serde::{Deserialize, Serialize};

use crate::container::deploy_enclave;
use crate::global::APP_CONFIG_DIR;
use crate::global::APP_NAME_PREFIX;
use crate::utils::handle_package;
use crate::utils::prepare_port_map;
use crate::HostConfig;

#[derive(Debug, Default)]
pub struct HostResources {
    pub existing_apps: HashSet<String>,
    pub reserved_vcpus: u32,
    pub reserved_memory: u32,
    pub reserved_host_ports: HashSet<u16>,
}

impl HostResources {
    // TODO: implement load and save
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct App {
    pub uuid: String,
    pub name: String,
    pub package_path: String,
    pub status: String,
    pub admin: String,
    pub app_resource: ResourceConfig,
    pub mapped_ports: Vec<(u16, u16)>,
}

impl App {
    pub async fn new(
        new_app_req: AppDeployConfig,
        host_config: &HostConfig,
        host_resource: &mut HostResources,
    ) -> Result<Self> {
        let app_uuid = new_app_req.uuid.clone();

        if host_config.max_cores_per_app < new_app_req.resource.vcpu {
            return Err(anyhow!("too many vcpus for app"));
        }
        if host_config.max_vcpu_reservation
            < host_resource
                .reserved_vcpus
                .saturating_add(new_app_req.resource.vcpu)
        {
            return Err(anyhow!("vcpus not available"));
        }
        if host_config.max_mem_reservation_mb
            < host_resource
                .reserved_memory
                .saturating_add(new_app_req.resource.memory_mb)
        {
            return Err(anyhow!("not enough memory available"));
        }
        if new_app_req.resource.disk_mb < 128 {
            return Err(anyhow!("disk too small"));
        }

        let package_url = new_app_req.package_url.clone();
        let mapped_ports = prepare_port_map(new_app_req.resource.port.clone()).await;
        let app_name = format!("{APP_NAME_PREFIX}-{app_uuid}");

        let unarchive_dir =
            handle_package(package_url, app_uuid.clone(), host_config.delete_archive).await?;

        let exit_code =
            deploy_enclave(&unarchive_dir, app_name.clone(), mapped_ports.clone()).await?;

        if exit_code != 0 {
            // TODO: cleanup unarchive_dir
            return Err(anyhow!("Failed to deploy enclave"));
        }

        let app_instance = Self {
            uuid: app_uuid,
            name: app_name,
            package_path: unarchive_dir,
            status: "running".to_string(),
            admin: new_app_req.admin_pubkey,
            app_resource: new_app_req.resource,
            mapped_ports,
        };
        app_instance.write_config()?;
        host_resource
            .existing_apps
            .insert(app_instance.uuid.clone());

        Ok(app_instance)
    }

    fn write_config(&self) -> Result<()> {
        let mut file = File::create(APP_CONFIG_DIR.to_string() + &self.uuid + ".yaml")?;
        file.write_all(serde_yml::to_string(self)?.as_bytes())?;
        Ok(())
    }

    pub async fn delete_container(&mut self, container_uuid: String) -> Result<()> {
        let _ = container_uuid;
        // TODO: implement delete
        /*
        let Some(container_position) = self
            .existing_apps
            .iter()
            .position(|c| c.uuid == container_uuid)
        else {
            println!("Container \"{container_uuid}\" not found");
            return Err(anyhow!("Container not found"));
        };

        let container = &self.containers[container_position];

        let container_name = format!("{APP_NAME_PREFIX}-{}", container.uuid);
        delete_enclave(container_name)?;

        self.containers.remove(container_position);
         */

        Ok(())
    }
}
