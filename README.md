# Alloy Examples

These examples demonstrate the main features of [alloy](https://github.com/alloy-rs/alloy) and [alloy-core](https://github.com/alloy-rs/core) as well as how to use them.

[![Telegram chat][telegram-badge]][telegram-url]

[`ethers-rs`]: https://github.com/gakonst/ethers-rs
[telegram-badge]: https://img.shields.io/endpoint?color=neon&style=for-the-badge&url=https%3A%2F%2Ftg.sumanjay.workers.dev%2Fethers_rs
[telegram-url]: https://t.me/ethers_rs

## Usage

To run an example, use the command `cargo run --example <Example>`:

```sh
cargo run --example mnemonic_signer
```

Examples that query a live network or fork it with Anvil require you to supply an endpoint:

```sh
RPC_URL=https://your-ethereum-endpoint cargo run --example http
```

WebSocket and IPC examples use `WS_URL` and `IPC_PATH`, respectively. Examples with authentication
also list their required credential variables in the error they return.

The fallback-layer example accepts a comma-separated list instead:

```sh
RPC_URLS=https://first-endpoint,https://second-endpoint cargo run --example fallback_layer
```

Use an endpoint for the network named by the example. For example, `any_network` expects an
Arbitrum Sepolia endpoint, while mainnet contract and ENS examples expect Ethereum mainnet.
Examples that fork a network also require [`anvil`](https://getfoundry.sh/anvil/overview/) in
`PATH`. Hardware-wallet and cloud-signer examples require the device or credentials described in
their source code.

For programmatic discovery, [`examples-index.json`](./examples-index.json) lists every example with
its summary, source path, exact command, network, environment variables, binaries, services, and
hardware requirements. The index is generated from Cargo metadata and the example source files.

## Overview

This repository contains the following examples:

- [x] Big numbers
  - [x] [Signed integers](./examples/big-numbers/examples/signed_numbers.rs)
  - [x] [Comparison and equivalence](./examples/big-numbers/examples/comparison_equivalence.rs)
  - [x] [Conversion](./examples/big-numbers/examples/conversion.rs)
  - [x] [Creating Instances](./examples/big-numbers/examples/create_instances.rs)
  - [x] [Math operations](./examples/big-numbers/examples/math_operations.rs)
  - [x] [Math utilities](./examples/big-numbers/examples/math_utilities.rs)
- [x] Comparison
  - [x] [Compare block headers between providers](./examples/comparison/examples/compare_new_heads.rs)
  - [x] [Compare pending transactions between providers](./examples/comparison/examples/compare_pending_txs.rs)
- [x] Contracts
  - [x] [Deploy with CREATE2](./examples/contracts/examples/deploy_create2.rs)
  - [x] [Deploy an ERC-1167 minimal proxy](./examples/contracts/examples/deploy_minimal_proxy.rs)
  - [x] [Deploy from artifact](./examples/contracts/examples/deploy_from_artifact.rs)
  - [x] [Deploy from bytecode](./examples/contracts/examples/deploy_from_bytecode.rs)
  - [x] [Deploy from contract](./examples/contracts/examples/deploy_from_contract.rs)
  - [x] [Deploy and link library](./examples/contracts/examples/deploy_and_link_library.rs)
  - [x] [Interact with ABI](./examples/contracts/examples/interact_with_abi.rs)
  - [x] [Interact with contract instance](./examples/contracts/examples/interact_with_contract_instance.rs)
  - [x] [Remove liquidity from a Uniswap V2-compatible pair](./examples/contracts/examples/remove_liquidity.rs)
  - [x] [Decode custom JSON-RPC errors](./examples/contracts/examples/jsonrpc_error_decoding.rs)
  - [x] [Decode revert data into custom errors](./examples/contracts/examples/revert_decoding.rs)
  - [x] [Handle unknown return types using `DynSol`](./examples/contracts/examples/unknown_return_types.rs)
  - [x] [Simple arbitrage profit calculator for WETH/DAI pools](./examples/contracts/examples/arb_profit_calc.rs)
  - [x] [Simulate an arbitrage between `Uniswap V2` and `Sushiswap`](./examples/contracts/examples/simulation_uni_v2.rs)
- [x] ENS
  - [x] [Look up ENS name from Ethereum address](./examples/ens/examples/address_lookup.rs)
  - [x] [Resolving ENS name to Ethereum address](./examples/ens/examples/name_resolution.rs)
- [x] Fillers (Middleware)
  - [x] [Gas estimation filler](./examples/fillers/examples/gas_filler.rs)
  - [x] [Nonce management filler](./examples/fillers/examples/nonce_filler.rs)
  - [x] [Recommended fillers](./examples/fillers/examples/recommended_fillers.rs)
  - [x] [Wallet management filler](./examples/fillers/examples/wallet_filler.rs)
  - [x] [Custom gas priority filler](./examples/fillers/examples/urgent_filler.rs)
- [x] Layers
  - [x] [Hyper layer transport](./examples/layers/examples/hyper_http_layer.rs)
  - [x] [Request / response logging layer](./examples/layers/examples/logging_layer.rs)
  - [x] [Retry-backoff layer](./examples/layers/examples/retry_layer.rs)
  - [x] [Fallback layer](./examples/layers/examples/fallback_layer.rs)
  - [x] [Delay layer](./examples/layers/examples/delay_layer.rs)
- [x] Node Bindings
  - [x] [Deploy contract on local Anvil instance](./examples/node-bindings/examples/anvil_deploy_contract.rs)
  - [x] [Fork instance on Anvil](./examples/node-bindings/examples/anvil_fork_instance.rs)
  - [x] [Fork provider on Anvil](./examples/node-bindings/examples/anvil_fork_provider.rs)
  - [x] [Local instance on Anvil](./examples/node-bindings/examples/anvil_local_instance.rs)
  - [x] [Local provider on Anvil](./examples/node-bindings/examples/anvil_local_provider.rs)
  - [x] [Local provider on Geth](./examples/node-bindings/examples/geth_local_instance.rs)
  - [x] [Local provider on Reth](./examples/node-bindings/examples/reth_local_instance.rs)
  - [x] [Mock WETH balance with Anvil](./examples/node-bindings/examples/anvil_set_storage_at.rs)
- [x] Primitives
  - [x] [Bytes and address types](./examples/primitives/examples/bytes_and_address_types.rs)
  - [x] [Hashing functions](./examples/primitives/examples/hashing_functions.rs)
- [x] Providers
  - [x] [Builder](./examples/providers/examples/builder.rs)
  - [x] [Builtin](./examples/providers/examples/builtin.rs)
  - [x] [HTTP with authentication](./examples/providers/examples/http_with_auth.rs)
  - [x] [HTTP](./examples/providers/examples/http.rs)
  - [x] [IPC](./examples/providers/examples/ipc.rs)
  - [x] [Mocking a Provider](./examples/providers/examples/mocking.rs)
  - [x] [Wrapping a Provider](./examples/providers/examples/wrapped_provider.rs)
  - [x] [DynProvider](./examples/providers/examples/dyn_provider.rs)
  - [x] [Multicall Batching Layer](./examples/providers/examples/multicall_batching.rs)
  - [x] [Multicall Builder](./examples/providers/examples/multicall.rs)
  - [x] [WS](./examples/providers/examples/ws.rs)
  - [x] [WS with authentication](./examples/providers/examples/ws_with_auth.rs)
  - [x] [WS with configurable reconnects](./examples/providers/examples/ws_with_reconnect.rs)
  - [x] [JSON-RPC Batch Request](./examples/providers/examples/batch_rpc.rs)
  - [x] [Consensus x RPC types unification](./examples/providers/examples/embed_consensus_rpc.rs)
  - [x] [Basic provider with no fillers](./examples/providers/examples/basic_provider.rs)
- [x] Queries
  - [x] [Query contract storage](./examples/queries/examples/query_contract_storage.rs)
  - [x] [Query contract deployed bytecode](./examples/queries/examples/query_deployed_bytecode.rs)
  - [x] [Query logs](./examples/queries/examples/query_logs.rs)
  - [x] [Query logs in chunks](./examples/queries/examples/query_logs_chunked.rs)
- [x] `sol!` macro
  - [x] [Contracts](./examples/contracts/examples/deploy_from_contract.rs)
  - [x] [Events and errors](./examples/sol-macro/examples/events_errors.rs)
  - [x] [Decode returns](./examples/sol-macro/examples/decode_returns.rs)
  - [x] [Structs and enums](./examples/sol-macro/examples/structs_enums.rs)
  - [x] [User defined types](./examples/sol-macro/examples/user_defined_types.rs)
  - [x] [`all_derives` attribute](./examples/sol-macro/examples/all_derives.rs)
  - [x] [`extra_derives` attribute](./examples/sol-macro/examples/extra_derives.rs)
- [x] Subscriptions
  - [x] [Subscribe and watch blocks](./examples/subscriptions/examples/subscribe_blocks.rs)
  - [x] [Resume a canonical block stream](./examples/subscriptions/examples/watch_canonical_blocks.rs)
  - [x] [Resume a canonical log stream](./examples/subscriptions/examples/watch_canonical_logs.rs)
  - [x] [Watch and poll for contract event logs](./examples/subscriptions/examples/poll_logs.rs)
  - [x] [Subscribe and listen for specific contract event logs](./examples/subscriptions/examples/subscribe_logs.rs)
  - [x] [Subscribe and listen for all contract event logs](./examples/subscriptions/examples/subscribe_all_logs.rs)
  - [x] [Subscribe and listen to pending transactions in the public mempool](./examples/subscriptions/examples/subscribe_pending_transactions.rs)
  - [x] [Event multiplexer](./examples/subscriptions/examples/event_multiplexer.rs)
- [x] Transactions
  - [x] [Share one signer across multiple networks](./examples/transactions/examples/multi_network_signer.rs)
  - [x] [Decode input](./examples/transactions/examples/decode_input.rs)
  - [x] [Decode a receipt log](./examples/transactions/examples/decode_receipt_log.rs)
  - [x] [Encode and decode transaction envelopes](./examples/transactions/examples/encode_decode_transaction_envelopes.rs)
  - [x] [Encode and decode receipt envelopes](./examples/transactions/examples/encode_decode_receipt_envelopes.rs)
  - [x] [Get gas price in USD](./examples/transactions/examples/gas_price_usd.rs)
  - [x] [Simulate using `debug_traceCallMany`](./examples/transactions/examples/debug_trace_call_many.rs)
  - [x] [Simulate using `trace_callMany`](./examples/transactions/examples/trace_call_many.rs)
  - [x] [Trace call](./examples/transactions/examples/trace_call.rs)
  - [x] [Trace transaction](./examples/transactions/examples/trace_transaction.rs)
  - [x] [Transfer ERC20 token](./examples/transactions/examples/transfer_erc20.rs)
  - [x] [Transfer ERC20 token using a signed permit](./examples/transactions/examples/permit2_signature_transfer.rs)
  - [x] [Transfer ETH](./examples/transactions/examples/transfer_eth.rs)
  - [x] [Sign and send a raw transaction](./examples/transactions/examples/send_raw_transaction.rs)
  - [x] [Get a signed transaction hash before broadcasting](./examples/transactions/examples/hash_before_broadcast.rs)
  - [x] [Send legacy transaction](./examples/transactions/examples/send_legacy_transaction.rs)
  - [x] [Send EIP-1559 transaction](./examples/transactions/examples/send_eip1559_transaction.rs)
  - [x] [Send EIP-4844 transaction](./examples/transactions/examples/send_eip4844_transaction.rs)
  - [x] [Send EIP-7594 transaction](./examples/transactions/examples/send_eip7594_transaction.rs)
  - [x] [Send EIP-7702 transaction](./examples/transactions/examples/send_eip7702_transaction.rs)
  - [x] [Send private transaction using Flashbots Protect](./examples/transactions/examples/send_private_transaction.rs)
  - [x] [Send MEV bundle with `eth_sendBundle`](./examples/transactions/examples/send_bundle.rs)
  - [x] [Send transaction with access list](./examples/transactions/examples/with_access_list.rs)
- [x] Wallets
  - [x] [AWS signer](./examples/wallets/examples/aws_signer.rs)
  - [x] [GCP signer](./examples/wallets/examples/gcp_signer.rs)
  - [x] [Ledger signer](./examples/wallets/examples/ledger_signer.rs)
  - [x] [Private key signer](./examples/wallets/examples/private_key_signer.rs)
  - [x] [Mnemonic signer](./examples/wallets/examples/mnemonic_signer.rs)
  - [x] [Ethereum Wallet](./examples/wallets/examples/ethereum_wallet.rs)
  - [x] [Sign message](./examples/wallets/examples/sign_message.rs)
  - [x] [Verify message](./examples/wallets/examples/verify_message.rs)
  - [x] [Sign permit hash](./examples/wallets/examples/sign_permit_hash.rs)
  - [x] [Trezor signer](./examples/wallets/examples/trezor_signer.rs)
  - [x] [Turnkey signer](./examples/wallets/examples/turnkey_signer.rs)
  - [x] [Yubi signer](./examples/wallets/examples/yubi_signer.rs)
  - [x] [Keystore signer](./examples/wallets/examples/keystore_signer.rs)
  - [x] [Create keystore](./examples/wallets/examples/create_keystore.rs)
- [x] Advanced
  - [x] [AnyNetwork](./examples/advanced/examples/any_network.rs)
  - [x] [Decoding with `json_abi`](./examples/advanced/examples/decoding_json_abi.rs)
  - [x] [Encoding with `dyn_abi`](./examples/advanced/examples/encoding_dyn_abi.rs)
  - [x] [Static encoding with `sol!`](./examples/advanced/examples/encoding_sol_static.rs)
  - [x] [Using `foundry-fork-db`](./examples/advanced/examples/foundry_fork_db.rs)
  - [x] [Uniswap V2 arbitrage profit calculation using Alloy](./examples/advanced/examples/uniswap_u256_alloy_profit.rs)
  - [x] [Uniswap V2 arbitrage profit calculation using Ethers](./examples/advanced/examples/uniswap_u256_ethers_profit.rs)
  - [x] [Uniswap V2 arbitrage simulation](./examples/advanced/examples/uniswap_u256_alloy_simulation.rs)

## Contributing

Thanks for your help improving the project! We are so happy to have you! We have
[a contributing guide](./CONTRIBUTING.md) to help you get involved in the
Alloy project.

Pull requests will not be merged unless CI passes, so please ensure that your
contribution follows the linting rules and passes clippy.

#### License

<sup>
Licensed under either of <a href="LICENSE-APACHE">Apache License, Version
2.0</a> or <a href="LICENSE-MIT">MIT license</a> at your option.
</sup>

<br>

<sub>
Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in these crates by you, as defined in the Apache-2.0 license,
shall be dual licensed as above, without any additional terms or conditions.
</sub>
