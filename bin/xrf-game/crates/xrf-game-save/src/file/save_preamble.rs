use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::StateHasher;

/// Fixed front of a save file, little-endian.
///
/// In order: the magic, the format, the lengths of the header, thumbnail and body, the body's raw length, a hash of the
/// body, and a hash of everything before the body. Only the preamble has a fixed layout; the header is written by
/// name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SavePreamble {
  pub format: u32,
  pub header_length: u32,
  pub thumbnail_length: u32,
  /// Length of the compressed body, in bytes.
  pub body_length: u64,
  /// Length of the decompressed body, in bytes.
  pub body_raw_length: u64,
  /// `StateHasher` hash of the compressed body.
  pub body_hash: u64,
  /// `StateHasher` hash of the preamble before this field, the header and the thumbnail.
  pub front_hash: u64,
}

impl SavePreamble {
  /// Magic of a save file. As in PNG, the line break reveals a copy that converted line endings, and the last byte
  /// stops a console's `type` before the binary data.
  pub(crate) const MAGIC: [u8; 8] = *b"XRFGS\r\n\x1a";
  /// Layout version written by this build. It rises only when the preamble's own layout changes.
  pub(crate) const FORMAT: u32 = 1;
  pub(crate) const SIZE: usize = 52;
  /// Number of preamble bytes the front hash covers: all but the hash itself.
  pub(crate) const HASHED: usize = Self::SIZE - 8;
  /// Largest header a file may declare, 16 MiB, so a damaged length never causes a huge allocation.
  pub(crate) const MAX_HEADER: u32 = 16 << 20;
  /// Largest thumbnail a file may declare, 16 MiB, for the same reason.
  pub(crate) const MAX_THUMBNAIL: u32 = 16 << 20;
  /// Largest decompressed body a file may declare, 1 GiB, some hundred times a level's state.
  pub(crate) const MAX_BODY: u64 = 1 << 30;

  /// Returns the preamble's bytes.
  pub(crate) fn write(&self) -> [u8; Self::SIZE] {
    let mut bytes: [u8; Self::SIZE] = [0; Self::SIZE];
    let fields: [&[u8]; 8] = [
      &Self::MAGIC,
      &self.format.to_le_bytes(),
      &self.header_length.to_le_bytes(),
      &self.thumbnail_length.to_le_bytes(),
      &self.body_length.to_le_bytes(),
      &self.body_raw_length.to_le_bytes(),
      &self.body_hash.to_le_bytes(),
      &self.front_hash.to_le_bytes(),
    ];
    let mut offset: usize = 0;

    for field in fields {
      bytes[offset..offset + field.len()].copy_from_slice(field);
      offset += field.len();
    }

    bytes
  }

  /// Reads a preamble.
  ///
  /// # Errors
  ///
  /// Returns an error when the magic is not a save's, the format is newer than this build's, or a length exceeds its
  /// limit.
  pub(crate) fn read(bytes: &[u8; Self::SIZE]) -> XrfResult<Self> {
    if bytes[..8] != Self::MAGIC {
      return Err(XrfError::invalid("Not a save file: it does not start as one"));
    }

    let preamble: Self = Self {
      format: Self::read_u32(bytes, 8),
      header_length: Self::read_u32(bytes, 12),
      thumbnail_length: Self::read_u32(bytes, 16),
      body_length: Self::read_u64(bytes, 20),
      body_raw_length: Self::read_u64(bytes, 28),
      body_hash: Self::read_u64(bytes, 36),
      front_hash: Self::read_u64(bytes, 44),
    };

    if preamble.format > Self::FORMAT {
      return Err(XrfError::invalid(format!(
        "The save's file format {} is newer than this game's {}",
        preamble.format,
        Self::FORMAT
      )));
    }

    if preamble.header_length > Self::MAX_HEADER
      || preamble.thumbnail_length > Self::MAX_THUMBNAIL
      || preamble.body_raw_length > Self::MAX_BODY
    {
      return Err(XrfError::invalid(format!(
        "The save declares a {} byte header, a {} byte thumbnail and a {} byte body, past what a save holds",
        preamble.header_length, preamble.thumbnail_length, preamble.body_raw_length
      )));
    }

    Ok(preamble)
  }

  /// Returns the front hash of `prefix`, cut to its first [`Self::HASHED`] bytes, the header and the thumbnail.
  pub(crate) fn hash_front(prefix: &[u8], header: &[u8], thumbnail: &[u8]) -> u64 {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_bytes(&prefix[..Self::HASHED]);
    hasher.write_bytes(header);
    hasher.write_bytes(thumbnail);

    hasher.get_hash()
  }

  /// Returns the hash of the compressed body.
  pub(crate) fn hash_body(body: &[u8]) -> u64 {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_bytes(body);

    hasher.get_hash()
  }

  fn read_u32(bytes: &[u8; Self::SIZE], offset: usize) -> u32 {
    u32::from_le_bytes([bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]])
  }

  fn read_u64(bytes: &[u8; Self::SIZE], offset: usize) -> u64 {
    let mut word: [u8; 8] = [0; 8];

    word.copy_from_slice(&bytes[offset..offset + 8]);

    u64::from_le_bytes(word)
  }
}
