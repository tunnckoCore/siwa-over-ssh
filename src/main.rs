mod handler;
mod registry;
mod siwa;

use dashmap::DashMap;
use ethers::prelude::*;
use russh::server::{Config, Server};
use std::sync::Arc;

struct MyServer {
    handler: handler::SiwaHandler,
}

impl Server for MyServer {
    type Handler = handler::SiwaHandler;
    fn new_client(&mut self, _addr: Option<std::net::SocketAddr>) -> Self::Handler {
        // Clone state for each connection
        handler::SiwaHandler {
            nonces: self.handler.nonces.clone(),
            provider: self.handler.provider.clone(),
            registry: self.handler.registry,
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let provider = Arc::new(Provider::<Http>::try_from(
        "https://eth-mainnet.g.alchemy.com/v2/your-key",
    )?);

    // Fusaka-grade Host Key Configuration
    let mut config = Config::default();
    // Explicitly support p256 and ed25519
    config.preferred.key = &[
        russh::keys::key::SSH_ED25519,
        russh::keys::key::ECDSA_SHA2_NISTP256,
    ];

    let mut server = MyServer {
        handler: handler::SiwaHandler {
            nonces: Arc::new(DashMap::new()),
            provider,
            registry: "0x...".parse()?, // ERC-8004 Registry Address
        },
    };

    let key = russh_keys::key::KeyPair::generate_ed25519().unwrap();
    config.keys.push(key);

    println!("SIWA SSH Gateway starting on 0.0.0.0:2222");
    russh::server::run(Arc::new(config), "0.0.0.0:2222", server).await?;
    Ok(())
}
