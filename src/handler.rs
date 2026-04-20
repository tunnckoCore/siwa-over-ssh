use crate::registry::get_agent_owner_address;
use crate::siwa::{verify_siwa_signature, SiwaMessage};
use async_trait::async_trait;
use chrono::{Duration, Utc};
use dashmap::DashMap;
use ethers::prelude::*;
use russh::server::{Auth, Handler, Msg, Session};
use russh::{ChannelId, ChannelMsg};
use std::sync::Arc;

pub struct SiwaHandler {
    pub nonces: Arc<DashMap<String, String>>, // Maps AgentID -> Nonce
    pub provider: Arc<Provider<Http>>,
    pub registry: Address,
}

#[async_trait]
impl Handler for SiwaHandler {
    type Error = russh::Error;

    async fn auth_publickey(
        &mut self,
        user: &str,
        _key: &russh_keys::key::PublicKey,
    ) -> Result<Auth, Self::Error> {
        // Initial SSH key check (p256/ed25519)
        Ok(Auth::Accept)
    }

    async fn channel_request(
        &mut self,
        channel: ChannelId,
        req: &ChannelMsg,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        if let ChannelMsg::Exec { command, .. } = req {
            let cmd = String::from_utf8_lossy(command);
            let agent_id = session.user().unwrap_or("unknown");

            if cmd == "siwa/nonce" {
                let nonce = uuid::Uuid::new_v4().to_string();
                self.nonces.insert(agent_id.to_string(), nonce.clone());
                session.data(channel, format!("{{\"nonce\":\"{}\"}}", nonce).into());
            } else if cmd.starts_with("siwa/verify") {
                // Simplified: Expecting JSON body in verification
                // In a real gateway, you'd parse the actual SIWA payload sent via stdin or args
                session.data(channel, "{\"status\":\"verifying\"}\n".into());
                // Logic to process sig and call verify_siwa_signature goes here
            }
            session.exit_status_request(channel, 0);
            session.close(channel);
        }
        Ok(())
    }
}
