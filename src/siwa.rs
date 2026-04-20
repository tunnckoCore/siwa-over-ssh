use chrono::{DateTime, Utc};
use ethers::prelude::*;
use ethers::utils::hash_message;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SiwaMessage {
    pub domain: String,
    pub address: Address,
    pub statement: String,
    pub uri: String,
    pub version: String,
    pub chain_id: u64,
    pub nonce: String,
    pub issued_at: DateTime<Utc>,
    pub expiration_time: DateTime<Utc>, // THE SPEC REQUIRES THIS
    pub agent_id: String,
}

impl SiwaMessage {
    /// Reconstructs the EIP-4361/SIWA compliant message string for verification
    pub fn to_message_string(&self) -> String {
        format!(
            "{domain} wants you to sign in with your agent account:\n\
             {address}\n\n\
             {statement}\n\n\
             URI: {uri}\n\
             Version: {version}\n\
             Chain ID: {chain_id}\n\
             Nonce: {nonce}\n\
             Issued At: {issued_at}\n\
             Expiration Time: {expiration_time}",
            domain = self.domain,
            address = format!("{:?}", self.address),
            statement = self.statement,
            uri = self.uri,
            version = self.version,
            chain_id = self.chain_id,
            nonce = self.nonce,
            issued_at = self.issued_at.to_rfc3339(),
            expiration_time = self.expiration_time.to_rfc3339()
        )
    }
}

pub fn verify_siwa_signature(msg: &SiwaMessage, signature_hex: &str) -> anyhow::Result<bool> {
    // 1. Check Expiration (STRICT SPEC)
    if Utc::now() > msg.expiration_time {
        return anyhow::bail!("SIWA Message has expired");
    }

    // 2. Recover Address
    let sig: Signature = signature_hex.parse()?;
    let message_string = msg.to_message_string();
    let recovered = sig.recover(hash_message(message_string))?;

    Ok(recovered == msg.address)
}
