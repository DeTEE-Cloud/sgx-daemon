mod grpc;

use std::sync::Arc;

use grpc::DaemonServer;
use tokio::sync::RwLock;

#[derive(Debug, Default)]
pub struct DaemonState {
    pub containers: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Detee daemon");

    DaemonServer::new(Arc::new(RwLock::new(DaemonState::default())))
        .start()
        .await?;
    Ok(())
}
