use anyhow::Result;

use std::sync::Arc;
use std::{net::SocketAddr, str::FromStr};
use tokio::sync::RwLock;
use tonic::transport::Server;

use detee_shared::pb::daemon::daemon_service_server::{
    DaemonService as DaemonServicePB, DaemonServiceServer as DaemonServiceServerPB,
};
use detee_shared::pb::daemon::{
    ContainerFilters, ContainerInspectResp, ContainerListResp, DeleteContainerRes, NewContainerRes,
};
use detee_shared::pb::shared::Container as ContainerPB;

use detee_shared::types::shared::Container as ContainerConfig;

use crate::utils::handle_package;
use crate::DaemonState;

#[derive(Debug, Clone)]
pub struct DaemonServer {
    pub data: Arc<RwLock<DaemonState>>,
}

impl DaemonServer {
    pub fn new(data: Arc<RwLock<DaemonState>>) -> Self {
        Self { data }
    }

    pub async fn start(&self) -> Result<()> {
        let port: String = std::env::var("PORT").unwrap_or_else(|_| "33400".to_string());

        let addr = SocketAddr::from_str(format!("0.0.0.0:{port}").as_str())?;

        let daemon_server = DaemonServiceServerPB::new(DaemonServer::new(self.data.clone()));

        println!("Listening on {}", addr);

        Server::builder()
            .add_service(daemon_server)
            .serve(addr)
            .await?;
        Ok(())
    }
}

#[tonic::async_trait]
impl DaemonServicePB for DaemonServer {
    async fn create_container(
        &self,
        request: tonic::Request<ContainerPB>,
    ) -> Result<tonic::Response<NewContainerRes>, tonic::Status> {
        let req_data = request.into_inner();

        if req_data.package_url.is_none() || req_data.resource.is_none() {
            return Err(tonic::Status::data_loss("missing some data in request"));
        }
        let unarchive_dir = handle_package(req_data.package_url.clone().unwrap_or_default())
            .await
            .map_err(|err| tonic::Status::internal(err.to_string()))?;

        let req_container: ContainerConfig = req_data.into();
        let container_uuid = req_container.uuid.clone().unwrap_or_default().uuid;

        let mapped_ports = self
            .data
            .write()
            .await
            .create_new_container(req_container, unarchive_dir)
            .await
            .map_err(|err| tonic::Status::internal(err.to_string()))?;

        let mapped_ports = mapped_ports
            .into_iter()
            .map(|(host, container)| detee_shared::pb::shared::MappedPort {
                host_port: host.into(),
                container_port: container.into(),
            })
            .collect();

        return Ok(tonic::Response::new(NewContainerRes {
            container_id: Some(detee_shared::pb::shared::Uuid {
                uuid: container_uuid,
            }),
            status: "success".to_string(),
            ip_address: "".to_string(),
            mapped_ports,
        }));
    }

    async fn delete_container(
        &self,
        req: tonic::Request<ContainerFilters>,
    ) -> Result<tonic::Response<DeleteContainerRes>, tonic::Status> {
        let req_data = req.into_inner();
        if req_data.container_id.is_none() {
            return Err(tonic::Status::data_loss("missing container id"));
        }
        self.data
            .write()
            .await
            .delete_container(
                req_data.admin_pubkey,
                req_data.container_id.unwrap_or_default().uuid,
            )
            .await
            .map_err(|err| tonic::Status::internal(err.to_string()))?;

        return Ok(tonic::Response::new(DeleteContainerRes {
            ..Default::default()
        }));
    }

    async fn inspect_container(
        &self,
        req: tonic::Request<detee_shared::pb::shared::Uuid>,
    ) -> Result<tonic::Response<ContainerInspectResp>, tonic::Status> {
        dbg!(req);
        return Ok(tonic::Response::new(ContainerInspectResp {
            ..Default::default()
        }));
    }

    // async fn container_log(
    //     &self,
    //     req: tonic::Request<detee_shared::pb::shared::Uuid>,
    // ) -> Result<tonic::Response<Self::ContainerLogStream>, tonic::Status> {
    //     todo!()
    // }

    async fn list_containers(
        &self,
        req: tonic::Request<ContainerFilters>,
    ) -> Result<tonic::Response<ContainerListResp>, tonic::Status> {
        dbg!(req);
        return Ok(tonic::Response::new(ContainerListResp {
            ..Default::default()
        }));
    }
}
