use std::sync::LazyLock;

pub const NODE_PUBKEY: &str = "0xd0837609aedd53854651210327db90f5c2626188a00e940bbc9eea2c7e6838b7";
pub const ADMIN_PUBKEY: &str = "0x28a3a71197250b0fa4dd0f86288e07ec9cc78ce3338e21e2ebef84dd7780e3eb";

pub const PACKAGE_ARCHIVE_POSTFIX: &str = "-enclave_packager.tar.gz";
pub const PACKAGE_ARCHIVE_DIR_PATH: &str = "./enclave_archives";
pub const PACKAGE_DIR_PATH: &str = "./enclaves";

pub const APP_NAME_PREFIX: &str = "dtpm";

const DETEE_DIR_ENV_NAME: &str = "DETEE_DIR";

// TODO: try lazy static later

pub static USED_RESOURCES: LazyLock<String> = LazyLock::new(|| {
    let home = home::home_dir().unwrap().to_string_lossy().into_owned();
    std::env::var(DETEE_DIR_ENV_NAME)
        .unwrap_or(format!("{home}/.detee/app_daemon/used_resources.yaml"))
});

pub static DAEMON_CONFIG_DIR: LazyLock<String> = LazyLock::new(|| {
    let home = home::home_dir().unwrap().to_string_lossy().into_owned();
    std::env::var(DETEE_DIR_ENV_NAME).unwrap_or(format!("{home}/.detee/app_daemon/config.yaml"))
});

pub static APP_CONFIG_DIR: LazyLock<String> = LazyLock::new(|| {
    let home = home::home_dir().unwrap().to_string_lossy().into_owned();
    std::env::var(DETEE_DIR_ENV_NAME).unwrap_or(format!("{home}/.detee/app_daemon/deployed_apps/"))
});
