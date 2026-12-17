use xrf_archive::{ArchiveCompressor, ArchiveFileDescriptor, DbPayload};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::{XrayExtension, XrayExtensionOf};

use crate::pack::ArchivePackEntryOutcome;
use crate::pack::config::ArchivePackMode;
use crate::pack::volume::ArchiveEncodedEntry;

/// One entry encoded for a `.db` volume: LZO where the engine expects it and it pays, as read otherwise.
pub(crate) struct DbEntry {
  contents: Vec<u8>,
  size_real: u32,
  crc: u32,
  /// The compressed bytes, where compressing paid.
  coded: Option<Vec<u8>>,
  outcome: ArchivePackEntryOutcome<'static>,
}

impl DbEntry {
  /// Extensions the engine expects compressed, as xrCompress's `testVFS` decides; everything else is stored.
  ///
  /// Only text the engine parses is worth the LZO round trip: meshes, textures and sounds are compressed in their own
  /// formats.
  const COMPRESSED_EXTENSIONS: &[XrayExtension] = &[XrayExtension::Xml, XrayExtension::Ltx, XrayExtension::Script];

  /// Compression must save more than this to be worth keeping, matching xrCompress.
  const COMPRESSION_MARGIN: usize = 16;

  /// Encodes one entry, building `compressor` for the first that is compressed.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a file larger than an entry can describe.
  pub(super) fn encode(
    mode: ArchivePackMode,
    compressor: &mut Option<ArchiveCompressor>,
    name: &str,
    contents: Vec<u8>,
  ) -> XrfResult<Self> {
    let size_real: u32 = u32::try_from(contents.len()).map_err(|_| {
      XrfError::invalid(format!(
        "File '{name}' is {} bytes, larger than an archive entry can describe",
        contents.len()
      ))
    })?;
    let (coded, outcome): (Option<Vec<u8>>, ArchivePackEntryOutcome<'static>) =
      if mode == ArchivePackMode::Compress && Self::is_compressed_kind(name) {
        Self::compress(compressor, &contents)
      } else {
        (None, ArchivePackEntryOutcome::Stored)
      };

    Ok(Self {
      crc: ArchiveFileDescriptor::crc_of(&contents),
      contents,
      size_real,
      coded,
      outcome,
    })
  }

  /// What the volume holds for it: compressed where that paid, as read otherwise.
  pub(super) fn get_payload(&self) -> DbPayload<'_> {
    DbPayload {
      stored: self.get_stored(),
      size_real: self.size_real,
      crc: self.crc,
    }
  }

  fn get_stored(&self) -> &[u8] {
    self.coded.as_deref().unwrap_or(&self.contents)
  }

  /// Whether the engine expects an entry of this name compressed.
  fn is_compressed_kind(name: &str) -> bool {
    XrayExtensionOf::of(name)
      .known()
      .is_some_and(|extension| Self::COMPRESSED_EXTENSIONS.contains(&extension))
  }

  /// The compressed payload where compressing pays, with how the payload came to be. The sizes alone cannot tell a
  /// payload that reverted from one that was empty, hence the outcome.
  fn compress(
    compressor: &mut Option<ArchiveCompressor>,
    contents: &[u8],
  ) -> (Option<Vec<u8>>, ArchivePackEntryOutcome<'static>) {
    if contents.is_empty() {
      return (None, ArchivePackEntryOutcome::Empty);
    }

    let compressed: Vec<u8> = compressor.get_or_insert_with(ArchiveCompressor::new).compress(contents);

    // A payload that barely shrinks costs more to decompress than it saves, so it reverts to stored.
    // The reader tells the two apart by the sizes alone, so this must stay a real size difference.
    if compressed.len() + Self::COMPRESSION_MARGIN >= contents.len() {
      return (None, ArchivePackEntryOutcome::Reverted);
    }

    (Some(compressed), ArchivePackEntryOutcome::Compressed)
  }
}

impl ArchiveEncodedEntry for DbEntry {
  fn get_contents(&self) -> &[u8] {
    &self.contents
  }

  fn get_crc(&self) -> u32 {
    self.crc
  }

  fn get_size_compressed(&self) -> u64 {
    self.get_stored().len() as u64
  }

  fn get_outcome(&self) -> ArchivePackEntryOutcome<'static> {
    self.outcome
  }
}
