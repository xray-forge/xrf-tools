use std::sync::Arc;

use xrf_bytes::DeclaredCount;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, read_exact_at};
use xrf_hash::Crc32;
use xrf_lzo::LzoDecoder;

/// Row of a volume's name table, a file or a directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbVolumeEntry {
  /// Name relative to the volume's entry point.
  pub name: Arc<str>,
  /// Offset of the payload from the start of the volume, in bytes.
  pub offset: u64,
  /// Stored size in bytes.
  pub size_compressed: u64,
  /// Unpacked size in bytes.
  pub size_real: u64,
  /// CRC32 of the unpacked payload.
  pub crc: u32,
}

impl DbVolumeEntry {
  /// Returns whether a name ends in a separator, which marks a directory.
  pub(crate) fn is_directory_name(name: &str) -> bool {
    name.ends_with(['\\', '/'])
  }

  /// Returns whether the payload is LZO-compressed. A volume records no coding: only different sizes tell.
  pub fn is_compressed(&self) -> bool {
    self.size_compressed != self.size_real
  }

  /// Reads the unpacked contents from the open volume and checks their size and CRC32.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload lies past the end of the volume, cannot be allocated, does not decompress to the
  /// recorded size, or fails its checksum.
  pub fn read_bytes(&self, volume: &File) -> XrfResult<Vec<u8>> {
    let mut stored: Vec<u8> = DeclaredCount::new(self.size_compressed, "an archived entry").allocate_zeroed()?;

    read_exact_at(volume, &mut stored, self.offset)?;

    let contents: Vec<u8> = if self.is_compressed() {
      self.decompress(&stored)?
    } else {
      stored
    };
    let crc: u32 = Crc32::of(&contents);

    if crc != self.crc {
      return Err(XrfError::invalid(format!(
        "the payload unpacked with CRC {crc:#010x}, and its row records {:#010x}",
        self.crc
      )));
    }

    Ok(contents)
  }

  fn decompress(&self, stored: &[u8]) -> XrfResult<Vec<u8>> {
    let mut contents: Vec<u8> = DeclaredCount::new(self.size_real, "a decompressed archive entry").allocate_zeroed()?;
    let written: usize = LzoDecoder::decompress_into(stored, &mut contents)?;

    if written != contents.len() {
      return Err(XrfError::invalid(format!(
        "the payload decompressed to {written} bytes, and its row records {}",
        self.size_real
      )));
    }

    Ok(contents)
  }
}
