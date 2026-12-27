use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::{StateEncoder, StateKeys, StateSerialize};

use crate::file::save_compression::SaveCompression;
use crate::file::save_preamble::SavePreamble;
use crate::file::save_summary::SaveSummary;
use crate::header::save_header::SaveHeader;

/// Whole save: its header, its thumbnail, and its body, the game's state as `GameState::write_saved` encodes it.
///
/// A file holds the preamble, the header, the thumbnail, then the body as one zstd frame. Everything before the body
/// reads alone ([`SaveSummary`]).
#[derive(Clone, Debug, PartialEq)]
pub struct SaveFile {
  pub header: SaveHeader,
  /// Thumbnail as PNG, empty for none.
  pub thumbnail: Vec<u8>,
  /// Encoded state, uncompressed.
  pub body: Vec<u8>,
}

impl SaveFile {
  /// Returns the file's bytes, with the body compressed at `compression`.
  ///
  /// # Errors
  ///
  /// Returns an error when the header, thumbnail or body exceeds its limit, or the body does not compress.
  pub fn encode(&self, compression: SaveCompression) -> XrfResult<Vec<u8>> {
    if self.body.len() as u64 > SavePreamble::MAX_BODY {
      return Err(XrfError::invalid(format!(
        "A save's body of {} bytes is past the {} it may hold",
        self.body.len(),
        SavePreamble::MAX_BODY
      )));
    }

    let keys: StateKeys<'_> = StateKeys::default();
    let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

    self.header.write(&mut encoder);

    let header: Vec<u8> = encoder.finish()?;
    let body: Vec<u8> = compression.compress(&self.body)?;
    let header_length: u32 = Self::bound(header.len(), SavePreamble::MAX_HEADER, "header")?;
    let thumbnail_length: u32 = Self::bound(self.thumbnail.len(), SavePreamble::MAX_THUMBNAIL, "thumbnail")?;
    let mut preamble: SavePreamble = SavePreamble {
      format: SavePreamble::FORMAT,
      header_length,
      thumbnail_length,
      body_length: body.len() as u64,
      body_raw_length: self.body.len() as u64,
      body_hash: SavePreamble::hash_body(&body),
      front_hash: 0,
    };

    preamble.front_hash = SavePreamble::hash_front(&preamble.write(), &header, &self.thumbnail);

    let mut bytes: Vec<u8> = Vec::with_capacity(SavePreamble::SIZE + header.len() + self.thumbnail.len() + body.len());

    bytes.extend_from_slice(&preamble.write());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&self.thumbnail);
    bytes.extend_from_slice(&body);

    Ok(bytes)
  }

  /// Reads a whole save file, checking both hashes before decompressing the body.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is not a save, is truncated or damaged, has bytes after its body, or its header
  /// does not read.
  pub fn decode(bytes: &[u8]) -> XrfResult<Self> {
    let mut rest: &[u8] = bytes;
    let (preamble, SaveSummary { header, thumbnail }): (SavePreamble, SaveSummary) =
      SaveSummary::read_front(&mut rest)?;

    if rest.len() as u64 != preamble.body_length {
      return Err(XrfError::invalid(format!(
        "The save's body is {} bytes where its file declares {}",
        rest.len(),
        preamble.body_length
      )));
    }

    if SavePreamble::hash_body(rest) != preamble.body_hash {
      return Err(XrfError::invalid("The save's body is damaged: its hash does not match"));
    }

    Ok(Self {
      header,
      thumbnail,
      body: SaveCompression::decompress(rest, preamble.body_raw_length)?,
    })
  }

  /// Returns `length` as a `u32`, or an error naming `what` when it exceeds `bound`.
  fn bound(length: usize, bound: u32, what: &str) -> XrfResult<u32> {
    u32::try_from(length)
      .ok()
      .filter(|length| *length <= bound)
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "A save's {what} of {length} bytes is past the {bound} it may hold"
        ))
      })
  }
}
