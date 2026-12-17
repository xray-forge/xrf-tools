use xrf_archive::{ArchiveEntryCoding, XrfdbEncoder, XrfdbPayload};

use crate::pack::ArchivePackEntryOutcome;
use crate::pack::config::ArchivePackMode;
use crate::pack::volume::ArchiveEncodedEntry;

/// One entry encoded for an `.xrfdb` volume, whatever kind of file it is: LZ4 where that pays, as read otherwise.
pub(crate) struct XrfdbEntry {
  payload: XrfdbPayload,
  outcome: ArchivePackEntryOutcome<'static>,
}

impl XrfdbEntry {
  /// Bytes an entry is compressed by several workers from: less is done before it could hold the others up.
  const PARALLEL_SIZE_MIN: usize = 4 * xrf_units::BYTES_PER_MEGABYTE as usize;

  /// Encodes one entry, building `encoder` for the first that is compressed.
  pub(super) fn encode(mode: ArchivePackMode, encoder: &mut Option<XrfdbEncoder>, contents: Vec<u8>) -> Self {
    if mode == ArchivePackMode::Store {
      return Self {
        payload: XrfdbPayload::new_raw(contents),
        outcome: ArchivePackEntryOutcome::Stored,
      };
    }

    let payload: XrfdbPayload = if contents.len() < Self::PARALLEL_SIZE_MIN {
      encoder.get_or_insert_default().encode(contents)
    } else {
      XrfdbEncoder::encode_parallel(contents)
    };

    Self {
      outcome: if payload.get_contents().is_empty() {
        ArchivePackEntryOutcome::Empty
      } else if payload.get_coding() == ArchiveEntryCoding::Raw {
        ArchivePackEntryOutcome::Reverted
      } else {
        ArchivePackEntryOutcome::Compressed
      },
      payload,
    }
  }

  pub(super) fn get_payload(&self) -> &XrfdbPayload {
    &self.payload
  }
}

impl ArchiveEncodedEntry for XrfdbEntry {
  fn get_contents(&self) -> &[u8] {
    self.payload.get_contents()
  }

  fn get_crc(&self) -> u32 {
    self.payload.get_crc()
  }

  fn get_size_compressed(&self) -> u64 {
    self.payload.get_stored().len() as u64
  }

  fn get_outcome(&self) -> ArchivePackEntryOutcome<'static> {
    self.outcome
  }
}
