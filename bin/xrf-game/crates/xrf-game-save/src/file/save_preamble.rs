use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::StateHasher;

/// The fixed front of a save file, little-endian: the magic, the layout's format, the lengths of the header, thumbnail
/// and body, the body's raw length, then a hash of the body and one of everything before the body. It alone has a
/// fixed layout; the header after it is archived by name and tolerates change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SavePreamble {
  pub format: u32,
  pub header_length: u32,
  pub thumbnail_length: u32,
  /// The compressed body's length.
  pub body_length: u64,
  /// The body's length once decompressed.
  pub body_raw_length: u64,
  /// The `StateHasher` hash of the compressed body.
  pub body_hash: u64,
  /// The `StateHasher` hash of the preamble before this field, the header and the thumbnail.
  pub front_hash: u64,
}

impl SavePreamble {
  /// Names the file, an xrf game save: the line break shows a copy that turned line endings, and the last byte stops a
  /// console's `type` before binary follows, as PNG's do.
  pub(crate) const MAGIC: [u8; 8] = *b"XRFGS\r\n\x1a";
  /// The layout this build writes. Raised only when the preamble's own layout changes: what the header and body hold
  /// changes by name, with no format.
  pub(crate) const FORMAT: u32 = 1;
  pub(crate) const SIZE: usize = 52;
  /// The preamble's bytes the front hash covers: all but the hash itself.
  pub(crate) const HASHED: usize = Self::SIZE - 8;
  /// The largest header a file may declare, far above any real one, so a damaged length never sizes an allocation.
  pub(crate) const MAX_HEADER: u32 = 16 << 20;
  /// The largest thumbnail a file may declare, for the same reason.
  pub(crate) const MAX_THUMBNAIL: u32 = 16 << 20;
  /// The largest body a file may declare once decompressed, some hundred times a level's state, so a crafted frame
  /// never decompresses past it.
  pub(crate) const MAX_BODY: u64 = 1 << 30;

  /// Writes the preamble as a save file starts.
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

  /// Reads a preamble, refusing another file, a later layout and lengths past their bounds.
  ///
  /// # Errors
  ///
  /// When the magic is not a save's, the format is newer than this build's, or a length is past its bound.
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

  /// Hashes what the front hash covers: `prefix`, the preamble's first [`Self::HASHED`] bytes, then the header and the
  /// thumbnail.
  pub(crate) fn hash_front(prefix: &[u8], header: &[u8], thumbnail: &[u8]) -> u64 {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_bytes(&prefix[..Self::HASHED]);
    hasher.write_bytes(header);
    hasher.write_bytes(thumbnail);

    hasher.get_hash()
  }

  /// Hashes the compressed body.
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
