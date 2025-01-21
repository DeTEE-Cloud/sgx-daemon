use anyhow::Result;
use prost::Message;

use std::sync::Arc;
use std::{net::SocketAddr, str::FromStr};
use tokio::sync::RwLock;
use tonic::transport::Server;

use detee_shared::pb::daemon::daemon_service_server::{
    DaemonService as DaemonServicePB, DaemonServiceServer as DaemonServiceServerPB,
};
use detee_shared::pb::daemon::NewContainerRes;
use detee_shared::pb::shared::Container as ContainerPB;

use detee_shared::config::Container as ContainerConfig;

use crate::package::handle_package;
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
        let req_ip = request.remote_addr().unwrap().to_string();
        let req_data = request.into_inner();

        if req_data.package_url.is_none() || req_data.resource.is_none() {
            return Err(tonic::Status::data_loss("missing some data in request"));
        }
        let unarchive_dir = handle_package(req_data.package_url.clone().unwrap_or_default())
            .await
            .map_err(|err| tonic::Status::internal(err.to_string()))?;

        let req_container = ContainerConfig::decode(&req_data.encode_to_vec()[..]).unwrap();

        self.data
            .write()
            .await
            .create_new_container(req_ip, req_container, unarchive_dir)
            .await
            .map_err(|err| tonic::Status::internal(err.to_string()))?;

        return Ok(tonic::Response::new(NewContainerRes {
            status: "success".to_string(),
        }));
    }
}
