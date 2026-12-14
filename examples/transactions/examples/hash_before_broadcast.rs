//! Fill a transaction using local Anvil, sign it in Alloy, and compute its hash without
//! broadcasting. Requires Anvil on PATH; the example starts a fresh loopback-only node.

use alloy::{
    consensus::Transaction,
    eips::eip2718::Encodable2718,
    network::TransactionBuilder,
    node_bindings::Anvil,
    primitives::{keccak256, U256},
    providers::{Provider, ProviderBuilder},
    rpc::types::TransactionRequest,
};
use std::error::Error;

const LOCAL_CHAIN_ID: u64 = 31_337;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let anvil = Anvil::new().host("127.0.0.1").port(0_u16).chain_id(LOCAL_CHAIN_ID).try_spawn()?;
    let endpoint = anvil.endpoint_url();
    assert_eq!(endpoint.host_str(), Some("127.0.0.1"));
    let [sender, recipient, ..] = anvil.addresses() else {
        return Err("expected two Anvil test accounts".into());
    };
    let (sender, recipient) = (*sender, *recipient);

    // ProviderBuilder::new() enables the recommended fillers; WalletFiller signs locally.
    let provider = ProviderBuilder::new()
        .wallet(anvil.wallet().ok_or("Anvil test wallet unavailable")?)
        .connect_http(endpoint);
    let block_before = provider.get_block_number().await?;
    let pending_nonce = provider.get_transaction_count(sender).pending().await?;

    let request = TransactionRequest::default()
        .with_from(sender)
        .with_to(recipient)
        .with_value(U256::from(100));
    let envelope = provider.fill(request.clone()).await?.try_into_envelope()?;
    let hash = *envelope.tx_hash();

    assert_eq!(envelope.chain_id(), Some(LOCAL_CHAIN_ID));
    assert_eq!(envelope.nonce(), pending_nonce);
    assert!(envelope.gas_limit() > 0);
    assert_eq!(hash, keccak256(envelope.encoded_2718()));

    // The default NonceFiller<CachedNonceManager> reserves the next nonce on fill, not send.
    // The nonce is part of the signed transaction, so refilling changes the hash. If you need
    // to send the transaction you hashed, keep the original signed envelope.
    // Discarding an envelope and refilling with the same provider can leave a nonce gap.
    let refilled = provider.fill(request).await?.try_into_envelope()?;
    assert_eq!(refilled.nonce(), pending_nonce + 1);
    assert_ne!(*refilled.tx_hash(), hash);

    // Neither envelope was sent. The node has neither transaction and its state is unchanged.
    assert!(provider.get_transaction_by_hash(hash).await?.is_none());
    assert!(provider.get_transaction_by_hash(*refilled.tx_hash()).await?.is_none());
    let block_after = provider.get_block_number().await?;
    let nonce_after = provider.get_transaction_count(sender).pending().await?;
    assert_eq!(block_before, block_after);
    assert_eq!(pending_nonce, nonce_after);

    println!(
        "hash={hash} chain_id={LOCAL_CHAIN_ID} filled_nonce={} refilled_nonce={} node_pending_nonce={nonce_after} block={block_after}",
        envelope.nonce(),
        refilled.nonce(),
    );
    Ok(())
}
