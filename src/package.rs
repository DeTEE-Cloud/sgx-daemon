use anyhow::{anyhow, Result};
use chrono::Utc;
use flate2::read::GzDecoder;
use rand::Rng;
use reqwest::Client;
use std::io::BufReader;
use std::path::Path;
use std::process::Command;
use tar::Archive;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tokio::{fs, fs::File};

pub async fn handle_package(package_url: String) -> Result<String> {
    let dir_path = Path::new("./enclave_archives");
    fs::create_dir_all(dir_path).await?;

    let utc_time = Utc::now().format("%Y%m%d%H%M%S");

    let file_name = format!("{}-enclave_packager.tar.gz", utc_time);
    let file_path = dir_path.join(file_name);
    if let Err(e) = download_file(&package_url, &file_path).await {
        println!("Error downloading file: {:?}", e);
        return Err(anyhow!("Error downloading file"));
    }

    let downloaded_file = std::fs::File::open(file_path)?;
    let mut reader = BufReader::new(downloaded_file);
    let mut archive = Archive::new(GzDecoder::new(&mut reader));

    if let Err(er) = archive.entries() {
        dbg!(&er);
        return Err(anyhow!("Error: file not an archive: {er:?}"));
    };

    let unarchive_dir = format!("./enclaves/{}", utc_time);
    fs::create_dir_all(Path::new(&unarchive_dir)).await?;
    archive.unpack(&unarchive_dir)?;

    Ok(unarchive_dir)
}

pub async fn deploy_enclave(
    enclave_path: &str,
    container_name_uuid: String,
    publishing_ports: Vec<u32>,
    // ...
) -> Result<Vec<(u16, u16)>, Box<dyn std::error::Error>> {
    let port_map = prepare_port_map(publishing_ports).await;

    let port_maping_string = port_map
        .iter()
        .map(|(host, container)| format!("-p {host}:{container}"))
        .collect::<Vec<_>>()
        .join(" ");

    println!("Deploying enclave: {:?}", enclave_path);
    let docker_deploy_str = format!(
        r#"docker run --name dtpm-{container_name_uuid} -v {enclave_path}/enclave_packager:/enclave_packager \
        --device /dev/sgx/enclave --device /dev/sgx/provision {port_maping_string} noormohammedb/occlum-enclave:v1"#
    );

    println!("{}", &docker_deploy_str);

    let _child = Command::new("sh")
        .arg("-c")
        .arg(docker_deploy_str)
        .spawn()?;

    Ok(port_map)
}

pub async fn download_file(url: &str, file_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let response = client.get(url).send().await?;
    let data = response.bytes().await?;

    let mut file = File::create(file_path).await?;
    file.write_all(&data).await?;

    Ok(())
}

async fn prepare_port_map(mut publishing_ports: Vec<u32>) -> Vec<(u16, u16)> {
    publishing_ports.insert(0, 34500);
    let mut maped_ports = vec![];
    for port in publishing_ports {
        if is_port_available(port as u16).await {
            maped_ports.push((port as u16, port as u16));
        } else {
            let host_port = get_random_available_port().await.unwrap();
            maped_ports.push((host_port, port as u16));
        }
    }
    maped_ports
}

pub async fn get_random_available_port() -> Option<u16> {
    let mut rng = rand::rngs::OsRng;
    for _ in 0..1000 {
        let port = rng.gen_range(15000..45000);
        if is_port_available(port).await {
            return Some(port);
        }
    }
    None
}

async fn is_port_available(port: u16) -> bool {
    TcpListener::bind(&format!("127.0.0.1:{}", port))
        .await
        .is_ok()
}
