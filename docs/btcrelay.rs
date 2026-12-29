/// @action init
/// @brief Initialize the relay once at a trusted checkpoint. The context must cover the timestamp and difficulty history needed for the checkpoint.
/// @param network Bitcoin network identifier, such as bitcoin, signet or regtest.
/// @param checkpoint_height Height of the final header in the trusted context.
/// @param context One to 2,027 linked 80-byte Bitcoin headers in chronological order, ending at the checkpoint.
/// @param required Confirmation count between 1 and 144 inclusive.
/// @auth Only the btcrelay service account may perform this action.
/// @return No value. A failed check aborts the transaction.
fn init() {}

/// @action headers
/// @brief Submit headers for a network that does not require Signet block signatures. The relay checks the parent chain and updates its selected tip when appropriate.
/// @param headers One to 32 80-byte Bitcoin headers in dependency order.
/// @auth Any sender may submit evidence. The relay checks the evidence before accepting it.
/// @return No value. A failed check aborts the transaction.
fn headers() {}

/// @action signetHeaders
/// @brief Submit Signet blocks with the coinbase data required for signature verification. The relay stores the accepted headers without the discarded proof.
/// @param blocks One to 16 SignetBlock records with an 80-byte header, coinbase bytes and a list of 32-byte hashes in Bitcoin wire order.
/// @auth Any sender may submit evidence. The relay checks the evidence before accepting it.
/// @return No value. A failed check aborts the transaction.
fn signetHeaders() {}

/// @action protect
/// @brief Protect a confirmed height that the Bitcoin bridge has already relied on.
/// @param block 32-byte block hash in Bitcoin wire order.
/// @auth Only btc may protect relay state.
/// @return No value. A failed check aborts the transaction.
fn protect() {}

/// @action setRequired
/// @brief Change the depth required for confirmation. Mainnet does not permit lowering it.
/// @param required Confirmation count between 1 and 144 inclusive.
/// @auth Only the btcrelay service account may perform this action.
/// @return No value. A failed check aborts the transaction.
fn setRequired() {}

/// @action check
/// @brief Require a live relay and a canonical block with sufficient confirmations.
/// @param block 32-byte block hash in Bitcoin wire order.
/// @auth Public read. No account-specific authority is required.
/// @return The confirmed header. An unavailable or insufficiently confirmed block aborts the call.
fn check() {}

/// @action findAt
/// @brief Look up one height on the selected Bitcoin chain.
/// @param height Bitcoin block height on the selected chain.
/// @auth Public read. No account-specific authority is required.
/// @return The stored header, or no value if unavailable.
fn findAt() {}

/// @action getState
/// @brief Read the complete relay configuration and current state.
/// @auth Public read. No account-specific authority is required.
/// @return The initialized Relay record. Reading before initialization aborts.
fn getState() {}

/// @action findState
/// @brief Check whether this relay has been initialized.
/// @auth Public read. No account-specific authority is required.
/// @return The Relay record, or no value before initialization.
fn findState() {}

/// @action findHeader
/// @brief Look up a stored header without a freshness or confirmation check.
/// @param block 32-byte block hash in Bitcoin wire order.
/// @auth Public read. No account-specific authority is required.
/// @return The matching header if present. Call check before relying on it for a proof.
fn findHeader() {}

/// @action shown
/// @brief Read the public summary used to initialize the client plugin’s live view.
/// @auth Public read. No account-specific authority is required.
/// @return The current summary or no value before initialization.
fn shown() {}

/// @action shownHeaders
/// @brief List recent selected-chain headers in reverse order for the client view.
/// @param count Maximum number of summaries to return.
/// @auth Public read. No account-specific authority is required.
/// @return At most 100 summaries. The list is empty before initialization.
fn shownHeaders() {}

/// @action assertLive
/// @brief Require a configured, unpaused relay with sufficiently recent chain state.
/// @auth Public read. No account-specific authority is required.
/// @return No value on success. An unavailable or stale relay aborts.
fn assertLive() {}
