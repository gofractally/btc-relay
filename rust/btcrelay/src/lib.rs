//! Permissionless, checkpoint-anchored Bitcoin header relay. Mainnet, signet and regtest have disjoint rules.
//! A signet header is accepted only with its coinbase transaction and Merkle branch, from which the
//! block signature (BIP 325) is verified in addition to proof of work.
use btc::bitcoin::{hashes::Hash, pow::Work};
use btcbridge_core as btc;
use psibase::*;

/// WHAT THE RELAY SAYS AS IT CHANGES: its UI event (kind 56), which a
/// client follows instead of reading the relay again
/// (gofractally/psibase#2583). The relay's own client plugin
/// (../client-plugin) keeps what this says and answers whoever shows it.
pub mod ui {
    use psio::pssz::BoundedString;

    /// The most bytes of a Bitcoin network's name.
    pub const MAX_NETWORK: usize = 16;
    /// The most bytes of the sentence that says why the relay stopped.
    pub const MAX_REASON: usize = 160;
    #[psibase::ui_events]
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum RelayUi {
        /// THE RELAY IS NOW THIS, WHOLE: it was set up (`init`), the
        /// newest block of the chain it selected is another (`headers`,
        /// `signetHeaders`: one event for all the headers of a
        /// transaction, and none when they changed nothing shown), its
        /// confirmations were changed (`setRequired`), or it STOPPED (a
        /// fork that would remove accepted state: `paused`, and why). To
        /// everybody. `height` and `time`: the newest block's height and
        /// its own time (seconds since 1970). `required`: the
        /// confirmations a block needs before a proof in it counts.
        /// `first`: the trusted block's height, the first a proof may
        /// name. A block of the selected chain above `height` is no
        /// longer of it.
        #[bit(0)]
        State {
            network: BoundedString<MAX_NETWORK>,
            height: u32,
            time: u32,
            required: u32,
            first: u32,
            paused: bool,
            reason: BoundedString<MAX_REASON>,
        },
        /// THE BLOCK AT `height` OF THE SELECTED CHAIN IS NOW THIS ONE: a
        /// header was taken onto the chain with the most work, or a fork
        /// with more work put another block at a height that had one. To
        /// everybody, one for each block, before the transaction's
        /// `State`. `id`: the block hash in Bitcoin wire order. `time`:
        /// the block's own (seconds since 1970). (The blocks `init` is
        /// given are not said one by one: they are read.)
        #[bit(1)]
        Header {
            height: u32,
            id: [u8; 32],
            time: u32,
        },
    }
}
use ui::RelayUi;

/// The relay as a page shows it: what [`ui::RelayUi::State`] says, and
/// what `shown` answers the relay's query service.
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::ToPsszSchema,
    psio::JsonText,
    psio::Serde,
)]
pub struct Shown {
    pub network: String,
    pub height: u32,
    pub time: u32,
    pub required: u32,
    /// The trusted block's height: the first a proof may name.
    pub first: u32,
    pub paused: bool,
    pub reason: String,
}

/// The most blocks `shownHeaders` answers.
pub const MAX_SHOWN_HEADERS: u32 = 100;

/// A block of the selected chain as a page lists it: what
/// [`ui::RelayUi::Header`] says, and what `shownHeaders` answers.
#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::ToPsszSchema,
    psio::JsonText,
    psio::Serde,
)]
pub struct ShownHeader {
    pub height: u32,
    /// The block hash in Bitcoin wire order.
    pub id: [u8; 32],
    /// The block's own time (seconds since 1970).
    pub time: u32,
}

#[psibase::service_tables]
pub mod tables {
    use super::*;
    #[table(name = "RelayTable", index = 0)]
    #[derive(
        Clone,
        Debug,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct Relay {
        pub network: String,
        pub checkpoint: [u8; 32],
        pub checkpoint_height: u32,
        pub tip: [u8; 32],
        pub height: u32,
        pub required: u32,
        pub protected_height: u32,
        pub paused: bool,
        pub reason: String,
    }
    impl Relay {
        #[primary_key]
        fn pk(&self) {}
    }
    #[table(name = "HeaderTable", index = 1)]
    #[derive(
        Clone,
        Debug,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct HeaderRow {
        #[primary_key]
        pub id: [u8; 32],
        pub height: u32,
        /// Exactly one Bitcoin wire header. Includes the parent at bytes 4..36.
        pub raw: [u8; 80],
        /// Accumulated work in big-endian order.
        pub chainwork: [u8; 32],
        pub times: Vec<u32>,
        pub epoch_start: u32,
    }
    #[table(name = "CanonicalTable", index = 2)]
    #[derive(
        Clone,
        Debug,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct Canonical {
        #[primary_key]
        pub height: u32,
        pub id: [u8; 32],
    }
    /// A signet header with the proof of its block signature: the raw coinbase transaction and the
    /// coinbase's Merkle branch (32-byte hashes in Bitcoin wire order, leaf to root).
    #[derive(
        Clone,
        Debug,
        psio::PsszPack,
        psio::PsszUnpack,
        psio::PsszView,
        psio::ToPsszSchema,
        psio::JsonText,
        psio::Serde,
    )]
    pub struct SignetBlock {
        pub header: [u8; 80],
        pub coinbase: Vec<u8>,
        pub branch: Vec<[u8; 32]>,
    }
}
pub use tables::*;
/// Only the display boundary formats the wire hash as a Bitcoin block ID.
pub fn display_hash(id: [u8; 32]) -> String {
    btc::bitcoin::BlockHash::from_byte_array(id).to_string()
}

fn must<T>(r: btc::Result<T>) -> T {
    r.unwrap_or_else(|e| abort_message(&e))
}
pub fn config() -> Relay {
    RelayTable::read()
        .get_index_pk()
        .get(&())
        .expect("Relay not initialized")
}
pub fn row(id: &[u8; 32]) -> HeaderRow {
    HeaderTable::read()
        .get_index_pk()
        .get(id)
        .expect("Unknown Bitcoin header")
}
// The table belongs to this service. Serialize the primary key with the
// table itself, then project only the fields needed from a single row buffer.
// The view cannot escape the closure. Foreign callers never supply this data.
fn with_header<T>(id: &[u8; 32], f: impl FnOnce(psio::PsszView<'_, HeaderRow>) -> T) -> Option<T> {
    let table = HeaderTable::read();
    let key = table.serialize_key(0, id);
    let bytes = kv_get_bytes(table.handle(), &key.data)?;
    Some(f(psio::PsszView::trusted(&bytes)))
}

fn raw_header(h: psio::PsszView<'_, HeaderRow>) -> &[u8; 80] {
    h.raw().bytes().try_into().unwrap()
}
fn work(h: psio::PsszView<'_, HeaderRow>) -> Work {
    Work::from_be_bytes(h.chainwork().bytes().try_into().unwrap())
}
fn tip_time(c: &Relay) -> u32 {
    with_header(&c.tip, |h| timestamp(raw_header(h))).expect("Unknown Bitcoin header")
}
/// The relay as a page shows it: the newest block's time is its header's.
pub fn shown(c: &Relay) -> Shown {
    Shown {
        network: c.network.clone(),
        height: c.height,
        time: tip_time(c),
        required: c.required,
        first: c.checkpoint_height,
        paused: c.paused,
        reason: c.reason.clone(),
    }
}
// Bitcoin's nTime is always a little-endian u32 at this offset. All
// headers passed here have already been validated on insertion.
fn timestamp(raw: &[u8; 80]) -> u32 {
    u32::from_le_bytes(raw[68..72].try_into().unwrap())
}
/// A text as an event says it: one that is too long is said empty.
fn said<const N: usize>(text: &str) -> psio::pssz::BoundedString<N> {
    psio::pssz::BoundedString::try_from_string(text.to_string())
        .unwrap_or_else(|_| psio::pssz::BoundedString::new())
}
/// Says the relay as it is now, to everybody.
fn say_state(c: &Relay) {
    RelayUi::State {
        network: said(&c.network),
        height: c.height,
        time: tip_time(c),
        required: c.required,
        first: c.checkpoint_height,
        paused: c.paused,
        reason: said(&c.reason),
    }
    .emit_public();
}
/// Says that the block at a height of the selected chain is now this one,
/// to everybody.
fn say_header(s: &ShownHeader) {
    RelayUi::Header {
        height: s.height,
        id: s.id,
        time: s.time,
    }
    .emit_public();
}
/// Keeps the relay's row as a transaction's headers left it, and says it
/// if what a page shows of it changed (the newest block, or that it
/// stopped).
fn keep(before: [u8; 32], c: &Relay) {
    RelayTable::read_write().put(c).unwrap();
    // Each caller requires a running relay. A new pause always changes the state.
    if before != c.tip || c.paused {
        say_state(c);
    }
}
fn now() -> u64 {
    // The preview SDK and Psinet use different claim types in the optional
    // consensus record. Read only the stable seconds field from Transact.
    let action = psibase::services::transact::Wrapper::pack_from(get_service()).currentBlock();
    let header = call_or_abort(
        action.sender,
        action.service,
        action.method,
        &action.rawData,
        0,
    );
    let time = psio::PsszView::<BlockHeader>::trusted(&header).time();
    u64::from(u32::from_le_bytes(time.bytes()[..4].try_into().unwrap()))
}
pub fn live() -> Relay {
    let c = config();
    assert!(!c.paused, "Bitcoin relay paused");
    let time = tip_time(&c);
    assert!(
        (time as u64).saturating_add(21600) >= now(),
        "Bitcoin relay is stale"
    );
    c
}
pub fn confirmed(id: &[u8; 32]) -> HeaderRow {
    let c = live();
    let h = row(id);
    assert!(h.height >= c.checkpoint_height, "Proof predates checkpoint");
    assert!(
        c.height
            .checked_sub(h.height)
            .map(|n| n >= c.required - 1)
            .unwrap_or(false),
        "Insufficient Bitcoin confirmations"
    );
    assert_eq!(
        CanonicalTable::read()
            .get_index_pk()
            .get(&h.height)
            .map(|r| r.id),
        Some(h.id),
        "Proof is not on selected chain"
    );
    h
}
/// Validate one header against its stored parent, store it and follow the chain with the most work.
/// `signet` carries the block-signature proof on a signed network. Returns false once the relay has
/// paused itself; the caller stores `c` in either case.
fn accept(
    c: &mut Relay,
    raw: [u8; 80],
    signet: Option<(&btc::SignetParams, &[u8], &[[u8; 32]])>,
    now: u64,
) -> bool {
    let h = must(btc::header_bytes(&raw));
    let id = h.block_hash().to_byte_array();
    let table = HeaderTable::read();
    let key = table.serialize_key(0, &id);
    // kv_get_into requires a nonempty destination. One byte is enough to
    // distinguish a duplicate from an absent row.
    if kv_get_into(table.handle(), &key.data, &mut [0], 0).is_some() {
        return true;
    }
    let parent_id = h.prev_blockhash.to_byte_array();
    let (height, mut times, start, parent_work) = with_header(&parent_id, |parent| {
        let previous = parent.height().get();
        assert!(
            previous >= c.checkpoint_height,
            "Fork precedes relay checkpoint"
        );
        let height = previous.checked_add(1).expect("Bitcoin height overflow");
        let start = parent.epoch_start().get();
        let mut times = Vec::with_capacity(11);
        times.extend(parent.times().iter().map(|t| t.get()));
        must(btc::validate_parsed_header(
            &h,
            height,
            &must(btc::header_bytes(raw_header(parent))),
            &times,
            start,
            &c.network,
            now,
        ));
        (height, times, start, work(parent))
    })
    .expect("Unknown Bitcoin header");
    if let Some((params, coinbase, branch)) = signet {
        // Proof of work alone means little on signet: require the block signature.
        must(btc::verify_signet_bytes(&h, coinbase, branch, params));
    }
    if times.len() == 11 {
        times.remove(0);
    }
    times.push(h.time);
    let epoch_start = if height % 2016 == 0 { h.time } else { start };
    let chainwork = parent_work + h.work();
    assert!(chainwork > parent_work, "Chainwork overflow");
    let candidate = HeaderRow {
        id,
        height,
        raw,
        chainwork: chainwork.to_be_bytes(),
        times,
        epoch_start,
    };
    HeaderTable::read_write().put(&candidate).unwrap();
    // Appending to the selected tip is the common case. Its work is
    // already known to be lower and no fork traversal is necessary.
    if parent_id != c.tip && chainwork <= with_header(&c.tip, work).expect("Unknown Bitcoin header")
    {
        return true;
    }
    let mut path = vec![ShownHeader {
        id,
        height,
        time: h.time,
    }];
    let mut parent = parent_id;
    let mut fork = height - 1;
    while parent != c.tip
        && CanonicalTable::read()
            .get_index_pk()
            .get(&fork)
            .map(|r| r.id)
            != Some(parent)
    {
        if path.len() >= 129 {
            c.paused = true;
            c.reason = "Higher-work fork exceeds bounded reorganization window".into();
            return false;
        }
        parent = with_header(&parent, |row| {
            let bytes = raw_header(row);
            path.push(ShownHeader {
                id: parent,
                height: fork,
                time: timestamp(bytes),
            });
            bytes[4..36].try_into().unwrap()
        })
        .expect("Unknown Bitcoin header");
        fork = fork.checked_sub(1).expect("Unlinked header history");
    }
    if fork < c.protected_height {
        c.paused = true;
        c.reason = format!(
            "Higher-work fork removes accepted Bitcoin state at height {}",
            c.protected_height
        );
        return false;
    }
    for old in (height..c.height).map(|n| n + 1) {
        CanonicalTable::read_write().erase(&old);
    }
    for h in path {
        say_header(&h);
        CanonicalTable::read_write()
            .put(&Canonical {
                height: h.height,
                id: h.id,
            })
            .unwrap();
    }
    c.tip = id;
    c.height = height;
    true
}
#[psibase::service(name = "btcrelay", tables = "tables", ui_events = "crate::ui::RelayUi")]
#[allow(non_snake_case)]
pub mod service {
    use super::*;
    #[action]
    fn init(network: String, checkpoint_height: u32, context: Vec<[u8; 80]>, required: u32) {
        assert_eq!(
            get_sender(),
            Wrapper::SERVICE,
            "Relay initialization authority"
        );
        assert!(
            RelayTable::read().get_index_pk().get(&()).is_none(),
            "Relay already initialized"
        );
        // Rejects unsupported networks; signet and bitcoin need the checkpoint's difficulty-epoch start.
        let needed = must(btc::context_start(&network, checkpoint_height));
        assert!((1..=144).contains(&required), "Confirmation policy range");
        assert!(
            !context.is_empty()
                && context.len() <= 2027
                && context.len() as u32 - 1 <= checkpoint_height,
            "Checkpoint context bounds"
        );
        let start = checkpoint_height - (context.len() as u32 - 1);
        assert!(
            start <= needed,
            "Checkpoint lacks timestamp/difficulty context"
        );
        let mut times = Vec::new();
        let mut epoch_start = 0;
        let mut previous = None;
        let mut sum = Work::from_be_bytes([0; 32]);
        let mut tip = [0; 32];
        for (n, raw) in context.into_iter().enumerate() {
            let h = must(btc::header_bytes(&raw));
            must(btc::check_pow(&h, &network));
            if let Some(id) = previous {
                assert_eq!(h.prev_blockhash, id, "Checkpoint context is not linked");
            }
            let height = start + n as u32;
            if height % 2016 == 0 {
                epoch_start = h.time;
            }
            times.push(h.time);
            if times.len() > 11 {
                times.remove(0);
            }
            let hash = h.block_hash();
            tip = hash.to_byte_array();
            sum = sum + h.work();
            previous = Some(hash);
            HeaderTable::read_write()
                .put(&HeaderRow {
                    id: tip,
                    height,
                    raw,
                    chainwork: sum.to_be_bytes(),
                    times: times.clone(),
                    epoch_start,
                })
                .unwrap();
            CanonicalTable::read_write()
                .put(&Canonical { height, id: tip })
                .unwrap();
        }
        let c = Relay {
            network,
            checkpoint: tip,
            checkpoint_height,
            tip,
            height: checkpoint_height,
            required,
            protected_height: checkpoint_height,
            paused: false,
            reason: String::new(),
        };
        RelayTable::read_write().put(&c).unwrap();
        say_state(&c);
    }
    #[action]
    fn headers(headers: Vec<[u8; 80]>) {
        assert!(
            !headers.is_empty() && headers.len() <= 32,
            "Header submission limit"
        );
        let mut c = config();
        assert!(!c.paused, "Relay paused");
        assert!(
            must(btc::signet_params(&c.network)).is_none(),
            "Signet headers need their block-signature proof: use signetHeaders"
        );
        let before = c.tip;
        let now = now();
        for raw in headers {
            if !accept(&mut c, raw, None, now) {
                break;
            }
        }
        keep(before, &c);
    }
    /// Signet: each header with its coinbase transaction and the coinbase's Merkle branch. The
    /// block signature is verified and the proof discarded; only the header is stored.
    #[action]
    fn signetHeaders(blocks: Vec<SignetBlock>) {
        assert!(
            !blocks.is_empty() && blocks.len() <= 16,
            "Header submission limit"
        );
        let mut c = config();
        assert!(!c.paused, "Relay paused");
        let params = must(btc::signet_params(&c.network)).expect("Not a signet relay");
        let before = c.tip;
        let now = now();
        for b in blocks {
            if !accept(
                &mut c,
                b.header,
                Some((&params, &b.coinbase, &b.branch)),
                now,
            ) {
                break;
            }
        }
        keep(before, &c);
    }
    #[action]
    fn protect(block: [u8; 32]) {
        assert_eq!(
            get_sender(),
            account!("btc"),
            "Only bridge can protect accepted state"
        );
        let h = confirmed(&block);
        let mut c = config();
        c.protected_height = c.protected_height.max(h.height);
        RelayTable::read_write().put(&c).unwrap();
    }
    /// The relay's own account may change how many confirmations a proof needs, within the
    /// range init accepts. On mainnet the depth may only be raised; signet and regtest may
    /// set any value in range. Nothing already accepted is undone.
    #[action]
    fn setRequired(required: u32) {
        assert_eq!(
            get_sender(),
            Wrapper::SERVICE,
            "Relay confirmation policy authority"
        );
        let mut c = config();
        must(btc::check_required_change(&c.network, c.required, required));
        c.required = required;
        RelayTable::read_write().put(&c).unwrap();
        say_state(&c);
    }
    #[action]
    fn check(block: [u8; 32]) -> HeaderRow {
        confirmed(&block)
    }
    #[action]
    fn getState() -> Relay {
        config()
    }
    /// The relay's state, or none before it is set up. For another app's
    /// query service, which cannot open this service's tables: it asks.
    #[action]
    fn findState() -> Option<Relay> {
        RelayTable::read().get_index_pk().get(&())
    }
    /// The relay as a page shows it, or none before it is set up: what
    /// `RelayUi::State` says each time it changes. For the relay's own
    /// query service, which a client plugin reads once and then follows
    /// the event.
    #[action]
    fn shown() -> Option<Shown> {
        RelayTable::read()
            .get_index_pk()
            .get(&())
            .map(|c| super::shown(&c))
    }
    /// The newest blocks of the selected chain as a page lists them,
    /// newest first: at most `count`, and at most 100. What
    /// `RelayUi::Header` says of each block as it is taken. For the
    /// relay's own query service.
    #[action]
    fn shownHeaders(count: u32) -> Vec<ShownHeader> {
        let Some(c) = RelayTable::read().get_index_pk().get(&()) else {
            return Vec::new();
        };
        // (From the trusted block on: the headers before it are kept for
        // the next block's time and difficulty rules, and no proof may
        // name one.)
        CanonicalTable::read()
            .get_index_pk()
            .range(c.checkpoint_height..=c.height)
            .rev()
            .take(count.min(MAX_SHOWN_HEADERS) as usize)
            .filter_map(|at| {
                with_header(&at.id, |h| ShownHeader {
                    id: at.id,
                    height: at.height,
                    time: timestamp(raw_header(h)),
                })
            })
            .collect()
    }
    /// A stored header by its block hash, or none. It says nothing of
    /// whether the block is confirmed or the relay live: `check` does.
    #[action]
    fn findHeader(block: [u8; 32]) -> Option<HeaderRow> {
        HeaderTable::read().get_index_pk().get(&block)
    }
    /// The header at a height of the selected chain, or none.
    #[action]
    fn findAt(height: u32) -> Option<HeaderRow> {
        let id = CanonicalTable::read().get_index_pk().get(&height)?.id;
        HeaderTable::read().get_index_pk().get(&id)
    }
    #[action]
    fn assertLive() {
        live();
    }
}

// psibase::Chain exposes the transaction, event and HTTP APIs only to
// the Wasm psitest runner. Codec tests also run as ordinary Cargo tests.
#[cfg(all(test, target_family = "wasm"))]
mod tests;

#[test]
fn row_projection_borrows_the_original_header() {
    let time = 1_700_000_000u32;
    let mut raw = [0; 80];
    raw[4..36].fill(0x12);
    raw[68..72].copy_from_slice(&time.to_le_bytes());
    raw[72..76].copy_from_slice(&0x207f_ffffu32.to_le_bytes());
    let header = btc::header_bytes(&raw).unwrap();
    let row = HeaderRow {
        id: header.block_hash().to_byte_array(),
        height: 12,
        raw,
        chainwork: header.work().to_be_bytes(),
        times: vec![time; 11],
        epoch_start: time,
    };
    let encoded = psio::to_pssz(&row);
    let view = psio::PsszView::<HeaderRow>::new_strict(&encoded).unwrap();
    let bytes = raw_header(view);
    assert!(encoded.as_ptr_range().contains(&bytes.as_ptr()));
    assert_eq!(*bytes, row.raw);
    assert_eq!(bytes[4..36], header.prev_blockhash.to_byte_array());
    assert_eq!(work(view), header.work());
    assert_eq!(timestamp(bytes), header.time);
    assert_eq!(display_hash(row.id), header.block_hash().to_string());
    assert!(psio::PsszView::<HeaderRow>::new_strict(&encoded[..encoded.len() - 1]).is_err());
}
