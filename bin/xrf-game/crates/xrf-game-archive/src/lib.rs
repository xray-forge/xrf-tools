#![doc = include_str!("../README.md")]

pub(crate) mod archived;
pub(crate) mod digest;
pub(crate) mod encoding;
pub(crate) mod reference;

#[cfg(test)]
mod tests;

// The derive's expansion names `::xrf_game_archive`, which this crate's own tests derive under too.
#[cfg(test)]
extern crate self as xrf_game_archive;

/// What the archive derive's code names and its users need not: not an interface of its own.
#[doc(hidden)]
pub mod __private {
  pub use xrf_error::XrfResult;
}

pub use xrf_game_archive_derive::Archived;

pub use crate::archived::archived::Archived;
pub use crate::archived::state_handle::StateHandle;
pub use crate::archived::state_writer::StateWriter;
pub use crate::digest::digest_writer::DigestWriter;
pub use crate::digest::field_digests::FieldDigests;
pub use crate::digest::state_hasher::StateHasher;
pub use crate::encoding::state_encoder::StateEncoder;
pub use crate::encoding::state_read_mode::StateReadMode;
pub use crate::encoding::state_read_note::StateReadNote;
pub use crate::encoding::state_reader::StateReader;
pub use crate::reference::state_key::StateKey;
pub use crate::reference::state_key_space::StateKeySpace;
pub use crate::reference::state_keys::StateKeys;
pub use crate::reference::state_resources::StateResources;
