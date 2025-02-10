use anyhow::Result;
use ed25519_dalek::SigningKey;
use log::{info, warn};
use std::fs::File;
use std::io::Write;
use std::sync::LazyLock;

pub const NODE_PUBKEY: &str = "0xd0837609aedd53854651210327db90f5c2626188a00e940bbc9eea2c7e6838b7";
pub const ADMIN_PUBKEY: &str = "0x28a3a71197250b0fa4dd0f86288e07ec9cc78ce3338e21e2ebef84dd7780e3eb";

pub const PACKAGE_ARCHIVE_POSTFIX: &str = "-enclave_packager.tar.gz";
pub const PACKAGE_ARCHIVE_DIR_PATH: &str = "./enclave_archives";
pub const PACKAGE_DIR_PATH: &str = "./enclaves";

pub const APP_NAME_PREFIX: &str = "dtpm";

const DETEE_DIR_ENV_NAME: &str = "DETEE_DIR";

pub static IP_INFO: LazyLock<IPInfo> = LazyLock::new(|| get_ip_info().unwrap());

pub static USED_RESOURCES_PATH: LazyLock<String> = LazyLock::new(|| {
    let home = home::home_dir().unwrap().to_string_lossy().into_owned();
    std::env::var(DETEE_DIR_ENV_NAME)
        .unwrap_or(format!("{home}/.detee/app_daemon/USED_RESOURCES_PATH.yaml"))
});

pub static DAEMON_CONFIG_PATH: LazyLock<String> = LazyLock::new(|| {
    let home = home::home_dir().unwrap().to_string_lossy().into_owned();
    std::env::var(DETEE_DIR_ENV_NAME).unwrap_or(format!("{home}/.detee/app_daemon/config.yaml"))
});

pub static APP_CONFIG_DIR: LazyLock<String> = LazyLock::new(|| {
    let home = home::home_dir().unwrap().to_string_lossy().into_owned();
    std::env::var(DETEE_DIR_ENV_NAME).unwrap_or(format!("{home}/.detee/app_daemon/deployed_apps/"))
});

pub static SECRET_KEY_PATH: LazyLock<String> = LazyLock::new(|| {
    let home = home::home_dir().unwrap().to_string_lossy().into_owned();
    std::env::var(DETEE_DIR_ENV_NAME)
        .unwrap_or(format!("{home}/.detee/app_daemon/node_secret_key.pem"))
});

pub static PUBLIC_KEY: LazyLock<String> = LazyLock::new(get_public_key);

#[derive(serde::Deserialize, Clone)]
pub struct IPInfo {
    pub country: String,
    pub region: String,
    pub city: String,
    pub ip: String,
}

fn get_ip_info() -> anyhow::Result<IPInfo> {
    let body = reqwest::blocking::get("https://ipinfo.io/".to_string())?.text()?;
    log::info!("Got the following data from ipinfo.io: {body}");
    Ok(serde_json::de::from_str(&body)?)
}

fn create_secret_key() -> Result<SigningKey> {
    let key_path = SECRET_KEY_PATH.to_string();
    info!("Creating new secret key at {}", key_path);
    let sk = SigningKey::generate(&mut rand::rngs::OsRng);
    let private_key_string = bs58::encode(sk.to_bytes()).into_string();
    let mut file = File::create(key_path)?;
    file.write_all(private_key_string.as_bytes())?;
    Ok(sk)
}

fn load_secret_key() -> Result<ed25519_dalek::SigningKey> {
    let secret_key_string = match std::fs::read_to_string(SECRET_KEY_PATH.to_string()) {
        Ok(secret_key_pem) => secret_key_pem,
        Err(e) => {
            warn!("Could not load secret key due to error: {e:?}");
            return create_secret_key();
        }
    };
    Ok(SigningKey::from_bytes(
        &bs58::decode(secret_key_string)
            .into_vec()?
            .try_into()
            .map_err(|_| bs58::decode::Error::BufferTooSmall)?,
    ))
}

pub fn sign_message(msg: &str) -> Result<String> {
    use ed25519_dalek::Signer;
    let key = load_secret_key()?;
    Ok(bs58::encode(key.sign(msg.as_bytes()).to_bytes()).into_string())
}

pub fn get_public_key() -> String {
    let pubkey = bs58::encode(load_secret_key().unwrap().verifying_key().to_bytes()).into_string();
    log::info!("Loaded the following public key: {pubkey}");
    pubkey
}
