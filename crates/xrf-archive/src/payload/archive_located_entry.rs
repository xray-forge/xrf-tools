use std::cmp::min;
use std::io::Write;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path, read_exact_at};
use xrf_hash::Crc32Hasher;
use xrf_job::parallel::current_thread_index;
use xrf_job::parallel::prelude::*;
use xrf_lzo::LzoDecoder;

use crate::archive_buffer::new_archive_buffer;
use crate::payload::archive_block_piece::ArchiveBlockPiece;
use crate::volume::{ArchiveBlockTable, ArchiveDescriptor, ArchiveEntryCoding, ArchiveFileDescriptor};

/// Entry whose stored byte range was checked against its open volume.
pub(super) struct ArchiveLocatedEntry<'a> {
  pub(super) file: &'a File,
  pub(super) volume: &'a ArchiveDescriptor,
  /// Block table of the entry's volume.
  pub(super) blocks: &'a ArchiveBlockTable,
  pub(super) descriptor: &'a ArchiveFileDescriptor,
}

impl ArchiveLocatedEntry<'_> {
  /// Bytes held in memory at a time while copying a raw entry.
  ///
  /// On one worker, 64 KiB took 1.06 times and 1 MiB 1.09 times as long as this. In a pool the time does not change,
  /// and each worker holds its own buffer.
  const COPY_BUFFER_SIZE: usize = 256 * 1024;

  /// Smallest unpacked size [`Self::read_bytes_parallel`] splits between workers.
  ///
  /// Four blocks of 256 KiB decompress 2.8 times as fast on four workers, and two blocks 1.5 times. Below this size at
  /// most 0.2 ms can be saved.
  const PARALLEL_SIZE_MIN: u64 = 1024 * 1024;

  /// Reads the unpacked contents into memory, checking the CRC32 of an LZO entry only.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload cannot be read or allocated, does not decompress to its recorded size, fails its
  /// checksum, or has an unknown coding.
  pub(super) fn read_bytes(&self) -> XrfResult<Vec<u8>> {
    if self.descriptor.coding == ArchiveEntryCoding::Lzo {
      return self.read_lzo();
    }

    self.ensure_known()?;

    let mut contents: Vec<u8> = self.new_buffer(self.descriptor.size_real, "an unpacked archive entry")?;

    self.read_range(0, &mut contents)?;

    Ok(contents)
  }

  /// Reads as [`Self::read_bytes`] does, decompressing a large LZ4 entry on every worker of the current pool.
  ///
  /// Outside a pool it reads on the calling thread, because splitting the work would start Rayon's unbounded global
  /// pool.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_bytes`].
  pub(super) fn read_bytes_parallel(&self) -> XrfResult<Vec<u8>> {
    if self.descriptor.coding != ArchiveEntryCoding::Lz4
      || self.descriptor.size_real < Self::PARALLEL_SIZE_MIN
      || current_thread_index().is_none()
    {
      return self.read_bytes();
    }

    let mut contents: Vec<u8> = self.new_buffer(self.descriptor.size_real, "an unpacked archive entry")?;

    ArchiveBlockPiece::split(self.blocks, self.descriptor, 0, &mut contents)?
      .into_par_iter()
      .try_for_each_init(Vec::new, |scratch, piece| piece.read(self.file, scratch))
      .map_err(|error| self.describe_failure(error))?;

    Ok(contents)
  }

  /// Reads the unpacked contents and checks their CRC32 in every coding.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_bytes`], and an invalid error when the checksum differs.
  pub(super) fn read_verified(&self) -> XrfResult<Vec<u8>> {
    let contents: Vec<u8> = self.read_bytes()?;

    if self.descriptor.coding != ArchiveEntryCoding::Lzo {
      self.ensure_crc(ArchiveFileDescriptor::crc_of(&contents))?;
    }

    Ok(contents)
  }

  /// Fills `target` with the unpacked bytes from `start` on.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_bytes`], and an invalid error when the range ends past the entry.
  pub(super) fn read_range(&self, start: u64, target: &mut [u8]) -> XrfResult {
    let descriptor: &ArchiveFileDescriptor = self.descriptor;
    let is_within: bool = start
      .checked_add(target.len() as u64)
      .is_some_and(|end| end <= descriptor.size_real);

    if !is_within {
      return Err(XrfError::invalid(format!(
        "cannot read {} bytes of '{}' from {start}, as it holds {}",
        target.len(),
        descriptor.name,
        descriptor.size_real
      )));
    }

    match descriptor.coding {
      // In range: the stored bytes end inside the volume, and a raw entry unpacks to as many.
      ArchiveEntryCoding::Raw => Ok(read_exact_at(self.file, target, descriptor.offset + start)?),
      ArchiveEntryCoding::Lz4 => self.read_blocks(start, target),
      ArchiveEntryCoding::Lzo => {
        // `start` fits a `usize`, as the whole entry was just read into memory.
        let contents: Vec<u8> = self.read_lzo()?;

        target.copy_from_slice(&contents[start as usize..][..target.len()]);

        Ok(())
      }
      ArchiveEntryCoding::Unknown(_) => self.ensure_known(),
    }
  }

  /// Copies the unpacked contents into an open file and checks their CRC32.
  ///
  /// Raw and LZ4 entries go through a bounded buffer and are checked once written. An LZO entry is decompressed whole
  /// and checked before anything is written.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_verified`], and an error when writing or resizing fails.
  pub(super) fn write_verified(&self, target: &mut File) -> XrfResult {
    let size: u64 = self.descriptor.size_real;

    self.ensure_known()?;

    if self.descriptor.coding == ArchiveEntryCoding::Lzo {
      target.write_all(&self.read_lzo()?)?;
    } else {
      // Whole blocks for an LZ4 entry, so that none is decompressed twice.
      let step: usize = if self.descriptor.coding == ArchiveEntryCoding::Lz4 {
        self.blocks.get_block_size() as usize
      } else {
        Self::COPY_BUFFER_SIZE
      };
      let mut buffer: Vec<u8> = self.new_buffer(min(step as u64, size), "a part of an archive entry")?;
      let mut position: u64 = 0;
      let mut hasher: Crc32Hasher = Crc32Hasher::new();

      while position < size {
        let part: &mut [u8] = &mut buffer[..min(step as u64, size - position) as usize];

        self.read_range(position, part)?;
        hasher.update(part);

        // `write_all`, because `write` can stop short and `set_len` would then pad the file to the right length.
        target.write_all(part)?;

        position += part.len() as u64;
      }

      self.ensure_crc(hasher.finalize())?;
    }

    target.set_len(size)?;

    Ok(())
  }

  /// Reads a range of an LZ4 entry, decompressing only the blocks it covers.
  fn read_blocks(&self, start: u64, target: &mut [u8]) -> XrfResult {
    let mut scratch: Vec<u8> = Vec::new();

    ArchiveBlockPiece::split(self.blocks, self.descriptor, start, target)?
      .into_iter()
      .try_for_each(|piece| piece.read(self.file, &mut scratch))
      .map_err(|error| self.describe_failure(error))
  }

  /// Reads and decompresses an LZO payload, checking its recorded size and CRC32.
  fn read_lzo(&self) -> XrfResult<Vec<u8>> {
    let descriptor: &ArchiveFileDescriptor = self.descriptor;
    let mut stored: Vec<u8> = self.new_buffer(descriptor.size_compressed, "an archived entry")?;

    read_exact_at(self.file, &mut stored, descriptor.offset)?;

    let mut contents: Vec<u8> = self.new_buffer(descriptor.size_real, "a decompressed archive entry")?;
    let written: usize =
      LzoDecoder::decompress_into(&stored, &mut contents).map_err(|error| self.describe_failure(error))?;

    if written != contents.len() {
      return Err(XrfError::invalid(format!(
        "'{}' from '{}' decompressed to {written} bytes, and its descriptor records {}.",
        descriptor.name,
        format_path(&self.volume.path),
        descriptor.size_real
      )));
    }

    self.ensure_crc(ArchiveFileDescriptor::crc_of(&contents))?;

    Ok(contents)
  }

  fn ensure_crc(&self, crc: u32) -> XrfResult {
    if crc != self.descriptor.crc {
      return Err(XrfError::invalid(format!(
        "'{}' from '{}' unpacked with CRC {crc:#010x}, and its descriptor records {:#010x}.",
        self.descriptor.name,
        format_path(&self.volume.path),
        self.descriptor.crc
      )));
    }

    Ok(())
  }

  /// Refuses an entry of an unknown coding, before its declared size is used.
  fn ensure_known(&self) -> XrfResult {
    if let ArchiveEntryCoding::Unknown(code) = self.descriptor.coding {
      return Err(XrfError::unsupported(format!(
        "'{}' from '{}' is stored in coding {code}, which these tools do not read",
        self.descriptor.name,
        format_path(&self.volume.path)
      )));
    }

    Ok(())
  }

  /// Adds the entry and volume to a decompression error. An IO error is returned unchanged.
  fn describe_failure(&self, error: XrfError) -> XrfError {
    if matches!(error, XrfError::Io { .. }) {
      return error;
    }

    XrfError::invalid(format!(
      "Failed to decompress '{}' from '{}': {error}.",
      self.descriptor.name,
      format_path(&self.volume.path)
    ))
  }

  fn new_buffer(&self, size: u64, what: &str) -> XrfResult<Vec<u8>> {
    let size: usize = usize::try_from(size)
      .map_err(|_| XrfError::invalid(format!("cannot hold the {size} bytes of '{}'", self.descriptor.name)))?;

    new_archive_buffer(size, what)
  }
}
