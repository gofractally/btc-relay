# Bitcoin relay

Inspect the selected Bitcoin chain, block headers and confirmation depth for proofs.

Use isolated development networks, test data and disposable keys. Browser tests do not require access to a funded account.

## Work in PsiDE

1. In **Open from GitHub**, choose **gofractally/btc-relay** on `main` or open this directory. Use the SDK version in [pside.lock](pside.lock).
2. Choose **Tests** → **Run all** or run `psidk test .` from this checkout. Both runners use [tests/suite.json](tests/suite.json) and local fixtures. Use `psidk test . --list` for exact names to pass to `--suite` or `--case`.
3. Review the pinned service interfaces in **Dependencies**. Build the web view and the Rust targets in [app.toml](app.toml) together. A successful build includes the service schemas, documentation, source snapshot and module digests.
4. Use a disposable development chain for integration tests. Review @btcrelay and all its companion accounts in [network.json](network.json) before approving installation.

## Reproduce the build

Install the [PsiSDK](https://github.com/gofractally/psisdk) matching [pside.lock](pside.lock) and put `psidk` on your PATH. Choose a fresh output directory outside the checkout.

```sh
psidk deps check .
psidk build . --profile release --out ../btc-relay-build
psidk verify ../btc-relay-build
```

## Source and maintenance

* [API and service documentation](docs/API.md)
* [Browser development](tools/README.md)
* [Rust service and client sources](rust)
* [App Store listing](appstore/listing.md)

Make changes and run the tests in this repository. A platform release selects a reviewed commit and package digest independently of the latest development branch.

## Check the target network

Before deployment, point `NETWORK_SCHEMAS` at the service schemas from the target chain's packages. Run both checks from this checkout.

```sh
psidk deps check . --source "$NETWORK_SCHEMAS"
psidk deps check providers --source "$NETWORK_SCHEMAS"
```

The [provider lock](providers/dependencies.lock) pins the single external service action the relay calls, `transact.currentBlock`. The preview SDK and Psinet differ in the layout of optional consensus claims. The relay reads only the block timestamp in seconds from the PSSZ header for its freshness checks. HTTP, IPFS and SetCode support deployment and serving the page. The relay does not call their actions.

Install only the main build. A new relay reports no network or headers until its owner selects a Bitcoin network and initializes a trusted checkpoint.
