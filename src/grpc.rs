use chrono::Utc;
use flate2::read::GzDecoder;
use reqwest::Client;
use std::io::BufReader;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::{net::SocketAddr, str::FromStr};
use tar::Archive;
use tokio::io::AsyncWriteExt;
use tokio::sync::RwLock;
use tokio::{fs, fs::File};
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

        if req_data.package_url.is_none() {
            return Err(tonic::Status::data_loss("Package URL not provided"));
        }

        let package_url = req_data.package_url.unwrap_or_default();
        let unarchive_dir = handle_package(package_url)
            .await
            .map_err(|err| tonic::Status::internal(err.to_string()))?;
        deploy_enclave(unarchive_dir)
            .await
            .map_err(|err| tonic::Status::internal(err.to_string()))?;

        return Ok(tonic::Response::new(NewContainerRes {
            status: "success".to_string(),
        }));
    }
}

async fn handle_package(package_url: String) -> Result<String, Box<dyn std::error::Error>> {
    let dir_path = Path::new("./enclave_archives");
    fs::create_dir_all(dir_path).await?;

    let utc_time = Utc::now().format("%Y%m%d%H%M%S");

    let file_name = format!("{}-enclave_packager.tar.gz", utc_time);
    let file_path = dir_path.join(file_name);
    if let Err(e) = download_file(&package_url, &file_path).await {
        println!("Error downloading file: {:?}", e);
        return Err("Error downloading file".into());
    }

    let downloaded_file = std::fs::File::open(file_path)?;
    let mut reader = BufReader::new(downloaded_file);
    let mut archive = Archive::new(GzDecoder::new(&mut reader));

    if let Err(er) = archive.entries() {
        dbg!(&er);
        return Err(format!("Error: file not an archive: {er:?}").into());
    };

    let unarchive_dir = format!("./enclaves/{}", utc_time);
    fs::create_dir_all(Path::new(&unarchive_dir)).await?;
    archive.unpack(&unarchive_dir)?;

    Ok(unarchive_dir)
}

async fn deploy_enclave(
    enclave_path: String,
    // enclave_name: String,
    // publishing_ports: Vec<u32>,
    // ...
) -> Result<(), Box<dyn std::error::Error>> {
    println!("Deploying enclave: {:?}", enclave_path);
    let docker_deploy_str = format!(
        "docker run --rm -v {enclave_path}:/enclave_packager --device /dev/sgx/enclave --device /dev/sgx/provision -p 34500:34500 -p 8080-8099:8080-8099 noormohammedb/occlum-enclave:v1");

    println!("{}", &docker_deploy_str);

    let mut child = Command::new("sh")
        .arg("-c")
        .arg(docker_deploy_str)
        .spawn()?;

    child.wait()?;

    dbg!(child);
    Ok(())
}

async fn download_file(url: &str, file_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let response = client.get(url).send().await?;
    let data = response.bytes().await?;

    let mut file = File::create(file_path).await?;
    file.write_all(&data).await?;

    Ok(())
}
