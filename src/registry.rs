use ethers::prelude::*;
use std::sync::Arc;

// ERC-8004 Registry ABI
abigen!(
    ERC8004Registry,
    r#"[
        function getAgentWallet(uint256 agentId) view returns (address)
        function ownerOf(uint256 tokenId) view returns (address)
    ]"#
);

pub async fn get_agent_owner_address(
    registry_address: Address,
    agent_id: U256,
    provider: Arc<Provider<Http>>,
) -> anyhow::Result<Address> {
    let client = Arc::new(registry_address);
    let contract = ERC8004Registry::new(registry_address, provider);

    // In SIWA, we verify the signature against the agent's designated wallet
    let wallet = contract.get_agent_wallet(agent_id).call().await?;
    Ok(wallet)
}
