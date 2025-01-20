use std::sync::Arc;
use std::{net::SocketAddr, str::FromStr};
use tokio::sync::RwLock;
use tonic::transport::Server;

use detee_shared::pb::daemon::daemon_service_server::{
    DaemonService as DaemonServicePB, DaemonServiceServer as DaemonServiceServerPB,
};
use detee_shared::pb::daemon::NewContainerRes;
use detee_shared::pb::shared::Container;

use crate::DaemonState;

#[derive(Debug, Clone)]
pub struct DaemonServer {
    pub data: Arc<RwLock<DaemonState>>,
}

impl DaemonServer {
    pub fn new(data: Arc<RwLock<DaemonState>>) -> Self {
        Self { data }
    }

    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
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
        request: tonic::Request<Container>,
    ) -> Result<tonic::Response<NewContainerRes>, tonic::Status> {
        let req_data = request.into_inner();
        dbg!(req_data);
        Ok(tonic::Response::new(NewContainerRes::default()))
    }
}
