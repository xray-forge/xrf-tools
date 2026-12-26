use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path};

use crate::archive_project::ArchiveProject;
use crate::payload::archive_located_entry::ArchiveLocatedEntry;
use crate::payload::archive_open_volume::ArchiveOpenVolume;
use crate::volume::{ArchiveDescriptor, ArchiveFileDescriptor};

/// Open volumes of one project, either all of them or the one holding an entry.
pub struct ArchiveOpenVolumes<'a> {
  project: &'a ArchiveProject,
  /// One slot per volume of [`ArchiveProject::list_archives`], empty for a volume that was not opened.
  files: Vec<Option<ArchiveOpenVolume>>,
}

impl<'a> ArchiveOpenVolumes<'a> {
  /// Opens every volume, failing when any of them does not open.
  pub(crate) fn open(project: &'a ArchiveProject) -> XrfResult<Self> {
    let files: Vec<Option<ArchiveOpenVolume>> = project
      .list_archives()
      .iter()
      .map(|archive| ArchiveOpenVolume::open(&archive.path).map(Some))
      .collect::<XrfResult<_>>()?;

    Ok(Self { project, files })
  }

  /// Opens only the volume holding an entry.
  pub(crate) fn open_one(project: &'a ArchiveProject, descriptor: &ArchiveFileDescriptor) -> XrfResult<Self> {
    let volume: &ArchiveDescriptor = project.get_volume_of(descriptor)?;
    let mut files: Vec<Option<ArchiveOpenVolume>> = project.list_archives().iter().map(|_| None).collect();

    files[descriptor.volume as usize] = Some(ArchiveOpenVolume::open(&volume.path)?);

    Ok(Self { project, files })
  }

  /// Returns the project of these volumes.
  pub fn get_project(&self) -> &ArchiveProject {
    self.project
  }

  /// Returns the directory an entry unpacks under, relative to the destination root.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry names a volume outside this project.
  pub fn get_unpack_root_of(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<&Path> {
    Ok(&self.project.get_volume_of(descriptor)?.output_root_path)
  }

  /// Reads the unpacked contents of an entry into memory, on the calling thread.
  ///
  /// Checks the CRC32 of an LZO entry only; [`Self::read_verified`] checks it for every coding.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry lies outside its volume or does not decompress, an unsupported error for
  /// an unknown coding, and an IO error when the volume cannot be read.
  pub fn read_bytes(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<Vec<u8>> {
    self.locate(descriptor)?.read_bytes()
  }

  /// Reads as [`Self::read_bytes`] does, decompressing an LZ4 entry of 1 MiB or more on every worker of the current
  /// Rayon pool. Any other entry, and any call made outside a pool, is read on the calling thread.
  ///
  /// The caller must not hold a lock that another job of the pool may wait for, including a `OnceLock` being
  /// initialized. While the calling thread waits, it runs other jobs of the pool, and one waiting for that lock would
  /// deadlock.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_bytes`].
  pub fn read_bytes_parallel(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<Vec<u8>> {
    self.locate(descriptor)?.read_bytes_parallel()
  }

  /// Reads the unpacked contents of an entry and checks their CRC32 in every coding.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_bytes`], and an invalid error when the checksum differs.
  pub fn read_verified(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<Vec<u8>> {
    self.locate(descriptor)?.read_verified()
  }

  /// Fills `target` with the unpacked bytes of an entry from `start` on, without a CRC32 check.
  ///
  /// A raw entry is read at that range only and an LZ4 entry by the blocks it covers, but an LZO entry is decompressed
  /// whole.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_bytes`], and an invalid error when the range ends past the entry.
  pub fn read_range(&self, descriptor: &ArchiveFileDescriptor, start: u64, target: &mut [u8]) -> XrfResult {
    self.locate(descriptor)?.read_range(start, target)
  }

  /// Copies the unpacked contents of an entry into an open file and checks their CRC32.
  ///
  /// Writes at the file's current position, then sets the file's length to the unpacked size, so the position must be
  /// zero. Only an LZO entry is held whole in memory.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::read_verified`], and an IO error when writing fails. The target can be left partly
  /// written.
  pub fn write_verified(&self, target: &mut File, descriptor: &ArchiveFileDescriptor) -> XrfResult {
    self.locate(descriptor)?.write_verified(target)
  }

  fn locate<'b>(&'b self, descriptor: &'b ArchiveFileDescriptor) -> XrfResult<ArchiveLocatedEntry<'b>> {
    let volume: &ArchiveDescriptor = self.project.get_volume_of(descriptor)?;

    // In range: `get_volume_of` checked the index, and `files` has one slot per volume.
    let Some(file) = &self.files[descriptor.volume as usize] else {
      return Err(XrfError::invalid(format!(
        "entry '{}' sits in {}, which was not opened for this read",
        descriptor.name,
        format_path(&volume.path)
      )));
    };

    file.locate(volume, self.project.get_blocks(descriptor.volume as usize), descriptor)
  }
}
