pub mod container;
pub mod data;
pub mod grpc;
pub mod utils;

use std::time::Duration;

pub use data::DaemonState;
use detee_shared::pb::daemon::BrainMessage;
use detee_shared::pb::daemon::DaemonMessage;
use detee_shared::pb::shared::ContainerContracts;
use tokio::sync::mpsc::Receiver;
use tokio::sync::mpsc::Sender;
use tokio::time::sleep;

pub struct Config {
    pub brain_url: String,
}

impl Default for Config {
    fn default() -> Self {
        let brain_url =
            std::env::var("BRAIN_URL").unwrap_or_else(|_| "http://127.0.0.1:31337".to_string());
        Self { brain_url }
    }
}

pub struct ContainerHandler {
    receiver: Receiver<BrainMessage>,
    sender: Sender<DaemonMessage>,
    config: Config,
    // res: state::Resources,
}

impl ContainerHandler {
    pub fn new(receiver: Receiver<BrainMessage>, sender: Sender<DaemonMessage>) -> Self {
        Self {
            receiver,
            sender,
            config: Config::default(),
        }
    }

    fn handle_contracts(&mut self, contracts: Vec<ContainerContracts>) -> () {
        dbg!(&contracts);
    }

    async fn run(mut self) -> () {
        while let Some(brain_msg) = self.receiver.recv().await {
            match brain_msg.msg {
                Some(msg) => {
                    dbg!(&msg);
                }
                None => {
                    log::error!("Brain disconnected");
                    break;
                }
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Detee daemon");

    loop {
        let (brain_msg_tx, brain_msg_rx) = tokio::sync::mpsc::channel(6);
        let (daemon_msg_tx, daemon_msg_rx) = tokio::sync::mpsc::channel(6);

        let mut container_handler = ContainerHandler::new(brain_msg_rx, daemon_msg_tx.clone());
        let brain_url = container_handler.config.brain_url.clone();

        match grpc::register_node(&container_handler.config).await {
            Ok(container_contracts) => container_handler.handle_contracts(container_contracts),

            Err(e) => log::error!("Failed to connect to brain: {e}"),
        }

        tokio::spawn(async move {
            container_handler.run().await;
        });

        log::info!("Connecting to brain...");
        if let Err(e) = grpc::connect_and_run(grpc::ConnectionData {
            brain_url,
            brain_msg_tx,
            daemon_msg_rx,
            daemon_msg_tx,
        })
        .await
        {
            log::error!("The connection broke: {e}");
        }
        sleep(Duration::from_secs(3)).await;
    }
}
