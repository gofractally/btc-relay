# Bitcoin relay

Follow the chain selected by the relay, check the required confirmation depth and inspect the latest block headers. A stopped relay displays its reason. The status page is read-only and opens without a wallet.

The relay keeps Bitcoin headers from a trusted starting block and follows the chain with the most accumulated work. Apps such as the Bitcoin bridge ask whether a block is eligible for a proof before verifying a transaction’s inclusion.

## How it works

- **Anyone can bring headers.** Each must link to a block the relay already
  has and carry its proof of work, under Bitcoin's own rules for its
  network: the target, the difficulty changes, the timestamps.
- **A block is confirmed** when enough blocks are on top of it (a number the
  relay is set up with) on the chain with the most work.
- **A fork with more work takes over.** If that would undo a block an app
  already relied on, the relay pauses.

## Networks

Bitcoin, signet and regtest, each with its own rules; a header of one is
never accepted on another. On signet every header also needs the block's
signature by the network's signers.

## What it trusts

Proof of work from its starting block, which whoever sets the relay up must
have verified independently. Headers and inclusion proofs are what a light
wallet checks, not full validation of Bitcoin.

## Who holds funds

Nobody: the relay holds no funds and no keys.
