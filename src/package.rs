use anyhow::{anyhow, Result};
use chrono::Utc;
use flate2::read::GzDecoder;
use reqwest::Client;
use std::io::BufReader;
use std::path::Path;
use std::process::Command;
use tar::Archive;
use tokio::io::AsyncWriteExt;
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
    // enclave_name: String,
    // publishing_ports: Vec<u32>,
    // ...
) -> Result<(), Box<dyn std::error::Error>> {
    println!("Deploying enclave: {:?}", enclave_path);
    let docker_deploy_str = format!(
        "docker run -v {enclave_path}/enclave_packager:/enclave_packager --device /dev/sgx/enclave --device /dev/sgx/provision -p 34500:34500 noormohammedb/occlum-enclave:v1");

    println!("{}", &docker_deploy_str);

    let child = Command::new("sh")
        .arg("-c")
        .arg(docker_deploy_str)
        .spawn()?;

    dbg!(child);
    Ok(())
}

pub async fn download_file(url: &str, file_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    let response = client.get(url).send().await?;
    let data = response.bytes().await?;

    let mut file = File::create(file_path).await?;
    file.write_all(&data).await?;

    Ok(())
}
