mod grpc;

use grpc::DaemonServer;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Detee daemon");

    DaemonServer::new().start().await?;
    Ok(())
}
