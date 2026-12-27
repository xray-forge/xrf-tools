use std::io::Read;

use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::{StateKeys, StateReadMode, StateReader};

use crate::file::save_preamble::SavePreamble;
use crate::header::save_header::SaveHeader;

/// Header and thumbnail of a save, read from the front of its file without its body.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveSummary {
  pub header: SaveHeader,
  /// Thumbnail as PNG, empty when the save has none.
  pub thumbnail: Vec<u8>,
}

impl SaveSummary {
  /// Reads the front of a save file from `reader`, leaving the reader at the body.
  ///
  /// # Errors
  ///
  /// Returns an error when the front is not a save's, is truncated or damaged, or its header does not read.
  pub fn read(reader: &mut impl Read) -> XrfResult<Self> {
    Self::read_front(reader).map(|(_, summary)| summary)
  }

  /// Reads the front of a save file from `reader`, with the preamble needed to read the body.
  pub(crate) fn read_front(reader: &mut impl Read) -> XrfResult<(SavePreamble, Self)> {
    let mut prefix: [u8; SavePreamble::SIZE] = [0; SavePreamble::SIZE];

    reader
      .read_exact(&mut prefix)
      .map_err(|error| XrfError::invalid(format!("The save ends inside its preamble: {error}")))?;

    let preamble: SavePreamble = SavePreamble::read(&prefix)?;
    let header: Vec<u8> = Self::read_exactly(reader, preamble.header_length, "header")?;
    let thumbnail: Vec<u8> = Self::read_exactly(reader, preamble.thumbnail_length, "thumbnail")?;

    if SavePreamble::hash_front(&prefix, &header, &thumbnail) != preamble.front_hash {
      return Err(XrfError::invalid(
        "The save's preamble, header or thumbnail is damaged: its hash does not match",
      ));
    }

    let keys: StateKeys<'_> = StateKeys::default();
    let header: SaveHeader = StateReader::new(&header, StateReadMode::Tolerant, &keys)?.read_whole()?;

    Ok((preamble, Self { header, thumbnail }))
  }

  /// Reads `length` bytes, already checked against the limit. `what` names them in an error.
  fn read_exactly(reader: &mut impl Read, length: u32, what: &str) -> XrfResult<Vec<u8>> {
    let mut bytes: Vec<u8> = vec![0; length as usize];

    reader
      .read_exact(&mut bytes)
      .map_err(|error| XrfError::invalid(format!("The save ends inside its {what}: {error}")))?;

    Ok(bytes)
  }
}
