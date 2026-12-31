# Dogecoin, Litecoin and Bitcoin Cash regtest relays

This directory extends the Bitcoin relay repository with a full-node-backed regtest adapter for the [wallet and bridge](https://github.com/gofractally/bitcoin/tree/codex/native-wallets/native) and [Pit](https://github.com/gofractally/exchange/tree/codex/pit-markets/pit). The installed Bitcoin relay and its schemas are unchanged.

## Run

Use Docker with Linux arm64 support, Node 22+, Python 3 and curl. The bootstrap downloads the [Dogecoin Core release](https://github.com/dogecoin/dogecoin/releases/tag/v1.14.9), [Litecoin Core release](https://github.com/litecoin-project/litecoin/releases/tag/v0.21.5.8) and [Bitcoin Cash Node release](https://github.com/bitcoin-cash-node/bitcoin-cash-node/releases/tag/v29.2.0). It checks the pinned archive digests and extracts just the daemons. The build installs libatomic in a separate image.

```sh
export PIT_COINS="$(mktemp -d)"
python3 native/prepare.py "$PIT_COINS"
docker build --platform linux/arm64 -t pit-coins:1 - < native/Coins.Dockerfile
node --test native/*.test.mjs
```

Use a dedicated directory. The process verifies the extracted binaries before mounting that directory read-only. A disposable container runs the three daemons with networking disabled, a read-only root and a temporary data volume. The test harness forwards local RPCs on standard input only. Never expose this driver to an app page. Closing input stops all three nodes and discards their chains.

## Verification boundary

`relay(coin, rpc)` is a trusted host adapter. An RPC instance is bound to a named network and checked against its regtest genesis. The adapter reads the selected header and its successor, checks the block ID over the first 80 bytes, reconstructs the transaction branch and rechecks the selected chain at proof use. The relay also checks the header and successor against the pinned regtest target `0x207fffff`. It compares the little-endian work value using SHA256d for [Bitcoin](https://github.com/bitcoin/bitcoin/blob/master/src/primitives/block.cpp) and [Bitcoin Cash](https://github.com/bitcoin-cash-node/bitcoin-cash-node/blob/master/src/primitives/block.cpp), and scrypt with N=1024, r=1, p=1 for [Litecoin](https://github.com/litecoin-project/litecoin/blob/v0.21.5.8/src/primitives/block.cpp) and [standalone Dogecoin](https://github.com/dogecoin/dogecoin/blob/v1.14.9/src/primitives/pureheader.cpp). It rejects [AuxPoW](https://github.com/dogecoin/dogecoin/blob/v1.14.9/src/dogecoin.cpp) and extended headers. A block ID alone is insufficient for scrypt coins. The host continues to rely on each node for chain selection and full consensus. A test invalidates an accepted block on each chain and checks that the proof becomes unusable.

The wallet adapter additionally calls Bitcoin's Rust `btcbridge_core::prove_transaction` on the raw transaction, header, index and siblings. Membership in a block alone cannot authorize a payment. The wallet adapter verifies the spent output, intended recipient and amount.

This is a local relay for testing. It does not independently select a maximum-work chain or accept arbitrary headers on Psibase. Deploying separate network services needs vetted chain-specific difficulty, checkpoints, scope, proof formats and reorganization handling. A BTC mainnet verifier cannot be reused by simply changing the network name. Do not feed these proofs to the existing BTC service.
