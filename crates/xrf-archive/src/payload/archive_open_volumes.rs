use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, format_path};

use crate::archive_project::ArchiveProject;
use crate::payload::archive_located_entry::ArchiveLocatedEntry;
use crate::payload::archive_open_volume::ArchiveOpenVolume;
use crate::volume::{ArchiveDescriptor, ArchiveFileDescriptor};

/// Volumes of one project, open, positioned to serve the entries they hold: every volume, or the one an entry sits in.
pub struct ArchiveOpenVolumes<'a> {
  project: &'a ArchiveProject,
  /// One slot per volume, positionally matching [`ArchiveProject::list_archives`], holding a handle where it was
  /// opened.
  files: Vec<Option<ArchiveOpenVolume>>,
}

impl<'a> ArchiveOpenVolumes<'a> {
  /// Opens every volume, so a run over many entries fails before reading any when one of them will not open.
  pub(crate) fn open(project: &'a ArchiveProject) -> XrfResult<Self> {
    let files: Vec<Option<ArchiveOpenVolume>> = project
      .list_archives()
      .iter()
      .map(|archive| ArchiveOpenVolume::open(&archive.path).map(Some))
      .collect::<XrfResult<_>>()?;

    Ok(Self { project, files })
  }

  /// Opens only the volume an entry sits in, for a read of that entry alone.
  pub(crate) fn open_one(project: &'a ArchiveProject, descriptor: &ArchiveFileDescriptor) -> XrfResult<Self> {
    let volume: &ArchiveDescriptor = project.get_volume_of(descriptor)?;
    let mut files: Vec<Option<ArchiveOpenVolume>> = project.list_archives().iter().map(|_| None).collect();

    files[descriptor.volume as usize] = Some(ArchiveOpenVolume::open(&volume.path)?);

    Ok(Self { project, files })
  }

  /// The project these volumes belong to.
  pub fn get_project(&self) -> &ArchiveProject {
    self.project
  }

  /// Where an entry unpacks to, relative to a destination root, from its volume's `entry_point`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry names a volume outside this project.
  pub fn get_unpack_root_of(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<&Path> {
    Ok(&self.project.get_volume_of(descriptor)?.output_root_path)
  }

  /// Reads one entry into memory, decompressing it when it is stored compressed, on the calling thread alone.
  ///
  /// The checksum is checked for an LZO entry alone; [`Self::read_verified`] checks every one.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry declares bytes past its volume's end or its payload cannot be
  /// decompressed, and an unsupported error when it is stored in a coding these tools do not know.
  pub fn read_bytes(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<Vec<u8>> {
    self.locate(descriptor)?.read_bytes()
  }

  /// Reads one entry as [`Self::read_bytes`] does, decompressing a large LZ4 one on every worker of the Rayon pool the
  /// call runs on. Any other entry, and any call made on no pool, is read on the calling thread alone.
  ///
  /// The caller must hold no lock another job of that pool may wait for, a `OnceLock` being filled included: while it
  /// waits for the other workers its thread takes up the pool's jobs, and one that waits for that lock never returns.
  ///
  /// # Errors
  ///
  /// Returns what [`Self::read_bytes`] does.
  pub fn read_bytes_parallel(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<Vec<u8>> {
    self.locate(descriptor)?.read_bytes_parallel()
  }

  /// Reads one entry as [`Self::read_bytes`] does and holds it to the checksum its volume recorded, however it is
  /// stored.
  ///
  /// # Errors
  ///
  /// Returns what [`Self::read_bytes`] does, and an invalid error when the checksum disagrees.
  pub fn read_verified(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<Vec<u8>> {
    self.locate(descriptor)?.read_verified()
  }

  /// Fills `target` with the entry's unpacked bytes from `start` on. A raw entry is read at that range and an LZ4 one
  /// by the blocks it touches; an LZO entry is decompressed whole, as it has no other way. No checksum covers a range.
  ///
  /// # Errors
  ///
  /// Returns what [`Self::read_bytes`] does, and an invalid error when the range reaches past the entry's end.
  pub fn read_range(&self, descriptor: &ArchiveFileDescriptor, start: u64, target: &mut [u8]) -> XrfResult {
    self.locate(descriptor)?.read_range(start, target)
  }

  /// Copies one entry into an already opened target, decompressing when it is stored compressed, and holds what was
  /// written to the checksum its volume recorded. Only an LZO entry is held whole in memory.
  ///
  /// # Errors
  ///
  /// Returns what [`Self::read_verified`] does, the target being written by then, and an IO error when the copy fails.
  pub fn write_verified(&self, target: &mut File, descriptor: &ArchiveFileDescriptor) -> XrfResult {
    self.locate(descriptor)?.write_verified(target)
  }

  fn locate<'b>(&'b self, descriptor: &'b ArchiveFileDescriptor) -> XrfResult<ArchiveLocatedEntry<'b>> {
    let volume: &ArchiveDescriptor = self.project.get_volume_of(descriptor)?;

    // In range: `get_volume_of` checked the index against `archives`, which `files` matches position for position.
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
