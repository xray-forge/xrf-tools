use std::fs::File;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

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

  /// Reads one entry into memory, decompressing it when it is stored compressed.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry declares bytes past its volume's end, its payload cannot be decompressed, or
  /// it fails the checksum its volume recorded.
  pub fn read_bytes(&self, descriptor: &ArchiveFileDescriptor) -> XrfResult<Vec<u8>> {
    self.locate(descriptor)?.read_bytes()
  }

  /// Copies one entry into an already opened target, decompressing when it is stored compressed.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the entry declares bytes past its volume's end, and an IO error when the copy fails.
  pub fn write_contents(&self, target: &mut File, descriptor: &ArchiveFileDescriptor) -> XrfResult {
    self.locate(descriptor)?.write_contents(target)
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

    file.locate(volume, descriptor)
  }
}
