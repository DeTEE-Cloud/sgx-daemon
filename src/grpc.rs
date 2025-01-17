use std::{net::SocketAddr, str::FromStr};

use tonic::transport::Server;

use detee_shared::pb::daemon::daemon_service_server::{
    DaemonService as DaemonServicePB, DaemonServiceServer as DaemonServiceServerPB,
};

use detee_shared::pb::daemon::NewContainerRes;
use detee_shared::pb::shared::Container;
pub struct DaemonServer {}

impl DaemonServer {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        let port: String = std::env::var("PORT").unwrap_or_else(|_| "33400".to_string());

        let data = Self {};
        let addr = SocketAddr::from_str(format!("0.0.0.0:{port}").as_str())?;

        let daemon_server = DaemonServiceServerPB::new(data);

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
