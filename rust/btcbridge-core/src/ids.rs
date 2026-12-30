//! Compact keys and values. The explorer's spelling belongs to TextForm.
//! The binary hash uses display byte order so lexicographic selection and
//! existing explorer cursors retain Bitcoin's displayed transaction order.
use bitcoin::{hashes::Hash, Txid};
use psio::json::TextForm;
use std::fmt::{self, Display, Write};

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    psio::Key,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::Serde,
)]
#[psio(definition_will_not_change)]
pub struct Hash32 {
    pub display_bytes: [u8; 32],
}
impl Hash32 {
    pub fn internal(mut bytes: [u8; 32]) -> Self {
        bytes.reverse();
        Self {
            display_bytes: bytes,
        }
    }
    pub fn from_id(id: Txid) -> Self {
        Self::internal(id.to_byte_array())
    }
    pub fn as_id(&self) -> Txid {
        let mut bytes = self.display_bytes;
        bytes.reverse();
        Txid::from_byte_array(bytes)
    }
}
impl TextForm for Hash32 {
    fn to_text(&self, out: &mut String) {
        out.push_str(&hex::encode(self.display_bytes));
    }
    fn from_text(text: &str) -> Option<Self> {
        let mut display_bytes = [0; 32];
        hex::decode_to_slice(text, &mut display_bytes).ok()?;
        Some(Self { display_bytes })
    }
}
impl Display for Hash32 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.as_id(), f)
    }
}
psio::json_text_form!(Hash32);

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    psio::Key,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::Serde,
)]
#[psio(definition_will_not_change)]
pub struct OutputId {
    pub txid: Hash32,
    pub vout: u32,
}
impl OutputId {
    pub const MAX: Self = Self {
        txid: Hash32 {
            display_bytes: [255; 32],
        },
        vout: u32::MAX,
    };
}
impl TextForm for OutputId {
    fn to_text(&self, out: &mut String) {
        write!(out, "{self}").unwrap();
    }
    fn from_text(text: &str) -> Option<Self> {
        let (hash, index) = text.split_once(':')?;
        if index.len() != 8 || !index.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some(Self {
            txid: Hash32::from_text(hash)?,
            vout: u32::from_str_radix(index, 16).ok()?,
        })
    }
}
impl Display for OutputId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{:08x}", self.txid, self.vout)
    }
}
psio::json_text_form!(OutputId);

/// The public explorer uses an empty string until payment, never an all-zero sentinel.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::Serde,
)]
pub struct PaymentId {
    pub paid: Option<Hash32>,
}
impl TextForm for PaymentId {
    fn to_text(&self, out: &mut String) {
        if let Some(id) = self.paid {
            id.to_text(out);
        }
    }
    fn from_text(text: &str) -> Option<Self> {
        Some(Self {
            paid: if text.is_empty() {
                None
            } else {
                Some(Hash32::from_text(text)?)
            },
        })
    }
}
impl Display for PaymentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.paid {
            Some(id) => Display::fmt(&id, f),
            None => Ok(()),
        }
    }
}
psio::json_text_form!(PaymentId);

#[derive(
    Clone,
    Debug,
    PartialEq,
    Eq,
    psio::Key,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::PsszView,
    psio::ToPsszSchema,
    psio::Serde,
)]
pub struct ScriptBytes {
    pub program: Vec<u8>,
}
impl TextForm for ScriptBytes {
    fn to_text(&self, out: &mut String) {
        out.push_str(&hex::encode(&self.program));
    }
    fn from_text(text: &str) -> Option<Self> {
        if text.len() > 68 {
            return None;
        }
        Some(Self {
            program: hex::decode(text).ok()?,
        })
    }
}
psio::json_text_form!(ScriptBytes);
