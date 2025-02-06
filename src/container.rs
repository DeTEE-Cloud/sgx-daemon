use anyhow::{anyhow, Result};
use std::process::Command;

pub async fn deploy_enclave(
    enclave_path: &str,
    container_name_uuid: String,
    port_map: Vec<(u16, u16)>,
) -> Result<i32> {
    let port_maping_string = port_map
        .iter()
        .map(|(host, container)| format!("-p {host}:{container}"))
        .collect::<Vec<_>>()
        .join(" ");

    println!("Deploying enclave: {:?}", enclave_path);
    let docker_deploy_str = format!(
        r#"docker run --name {container_name_uuid} -v {enclave_path}/enclave_packager:/enclave_packager \
        --device /dev/sgx/enclave --device /dev/sgx/provision {port_maping_string} noormohammedb/occlum-enclave:v1"#
    );

    let mut child = Command::new("sh")
        .arg("-c")
        .arg(docker_deploy_str)
        .spawn()?;

    let exit = child.wait()?;
    let exit_code = exit
        .code()
        .ok_or(anyhow!("No exit code, process terminated by a signal"))?;

    Ok(exit_code)
}

pub fn delete_enclave(container_name_uuid: String) -> Result<()> {
    println!("Deleting enclave: {:?}", &container_name_uuid);
    let docker_rm_str = format!(r#"docker container rm -f {container_name_uuid}"#);
    let _child = Command::new("sh").arg("-c").arg(docker_rm_str).spawn()?;

    Ok(())
}
