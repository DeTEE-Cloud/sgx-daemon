pub mod data;
pub mod grpc;
pub mod package;

pub use data::DaemonState;
use std::sync::Arc;

use grpc::DaemonServer;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Detee daemon");

    DaemonServer::new(Arc::new(RwLock::new(DaemonState::default())))
        .start()
        .await?;
    Ok(())
}
