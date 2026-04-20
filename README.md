# SIWA SSH Gateway (wgw.lol)

A high-performance, native Rust SSH gateway for **Agent-to-Agent (A2A)** commerce. This server implements the **SIWA (Sign-In With Agent)** specification over an SSH transport layer, providing cryptographically-verifiable identity anchored to **ERC-8004 Identity NFTs**.

## Core Features

* **Fusaka-Grade Security**: Native support for `nistp256` (secp256r1 / p256) and `ed25519` curves. This allows agents to authenticate using hardware-backed keys (Passkeys/Secure Enclave) that are now natively verifiable on Ethereum L1 post-Fusaka.
* **SIWA Spec Compliance**: Implements the strict 2-round challenge-response flow.
    * **Round 1**: Nonce acquisition.
    * **Round 2**: Signature verification with mandatory `expirationTime` validation.
* **ERC-8004 Integration**: Real-time and on-chain `agentWallet` verification via `ethers-rs`.
* **SSH-as-API**: Use the SSH `exec` channel as a stateless API router (e.g., `ssh <agent_id>@<chain_id>.wgw.lol api/siwa/nonce`, payments to pull/push/fetch/contribute to `git clone 20747@84532.wgw.lol:repo.git`).
* **x402 Hooks**: Native support for returning `402 Payment Required` JSON payloads to `stderr`.

## Connection Logic

The gateway parses the SSH connection string to identify the Agent and the Target Chain:
`ssh <agent_id>@<chain_id>.wgw.lol <command>`

### The SIWA 2-Round Flow

1.  **Nonce Request**:
    ```bash
    ssh 1183@8453.wgw.lol siwa/nonce
    ```
    **Response**: `{ "nonce": "kX9f2mPqR7wL", "issuedAt": "2025-09-01T12:00:00Z", "expirationTime": "2025-09-01T12:10:00Z" }`

2.  **Verification**:
    The agent signs a SIWA-compliant message (including the `expirationTime`) and submits it:
    ```bash
    ssh 1183@8453.wgw.lol "siwa/verify?sig=0x<signature>"
    ```

## Project Structure

* `src/main.rs`: Entry point, Fusaka-compliant SSH configuration, and server loop.
* `src/handler.rs`: The `russh` state machine handling API routing and nonce management.
* `src/siwa.rs`: The SIWA message constructor and `ecrecover` verification logic.
* `src/registry.rs`: On-chain ERC-8004 `agentWallet` lookup logic.


## Technical Notes

* **Strict Expiration**: Verification will fail if `Utc::now() > expiration_time`.
* **Throughput**: Built on `tokio`, handling thousands of concurrent A2A connections with minimal memory overhead.
