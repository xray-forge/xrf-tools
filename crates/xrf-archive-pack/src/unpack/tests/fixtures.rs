//! Synthetic archive projects the unpack tests are written against.

use std::io::Write;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use xrf_archive::{
  ArchiveBlockTable, ArchiveCompressor, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject,
  ArchiveVolumeContents, ArchiveVolumeFormat,
};
use xrf_error::XrfResult;
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedResources;

use crate::unpack::{ArchiveExtractOptions, ArchiveUnpackResult, ArchiveUnpacker};

pub(crate) struct Entry {
  name: &'static str,
  contents: &'static [u8],
  /// Stored LZO compressed, the way real archives hold most of their payload.
  is_compressed: bool,
  /// Its row records a checksum its contents do not have, as a volume damaged after packing reads.
  is_damaged: bool,
}

impl Entry {
  pub(crate) fn stored(name: &'static str, contents: &'static [u8]) -> Self {
    Self {
      name,
      contents,
      is_compressed: false,
      is_damaged: false,
    }
  }

  pub(crate) fn compressed(name: &'static str, contents: &'static [u8]) -> Self {
    Self {
      name,
      contents,
      is_compressed: true,
      is_damaged: false,
    }
  }

  /// Stored as it is, under a checksum it fails only once all of it has been copied out.
  pub(crate) fn damaged(name: &'static str, contents: &'static [u8]) -> Self {
    Self {
      name,
      contents,
      is_compressed: false,
      is_damaged: true,
    }
  }
}

/// Lay out entries end to end in one file and describe them, the way an archive stores its payload.
pub(crate) fn create_project(directory: &Path, entries: &[Entry]) -> ArchiveProject {
  let source: PathBuf = directory.join("files.db0");

  let mut payload: Vec<u8> = Vec::new();
  let mut rows: Vec<ArchiveFileDescriptor> = Vec::with_capacity(entries.len());

  // Rows in the order the case lists them, as a volume's name table lists its entries.
  for entry in entries {
    let offset: u64 = payload.len() as u64;

    // A compressed entry stores fewer bytes than it yields, which is exactly the case the reader used
    // to get wrong by copying `size_real` bytes straight out of the archive.
    let stored: Vec<u8> = if entry.is_compressed {
      ArchiveCompressor::new().compress(entry.contents)
    } else {
      entry.contents.to_vec()
    };

    payload.extend_from_slice(&stored);

    let crc: u32 = ArchiveFileDescriptor::crc_of(entry.contents);
    let descriptor: ArchiveFileDescriptor = ArchiveFileDescriptor::new(
      if entry.is_damaged { !crc } else { crc },
      entry.name.into(),
      offset,
      stored.len() as u64,
      entry.contents.len() as u64,
    );

    rows.push(descriptor);
  }

  xrf_fs::File::create(&source)
    .expect("test archive file")
    .write_all(&payload)
    .expect("test archive payload");

  // The volume the entries were laid out in. A project describes its volumes and its entries address them by
  // position, so a fixture that skipped this would be describing a set no reader could produce.
  let volume: ArchiveVolumeContents = ArchiveVolumeContents {
    descriptor: ArchiveDescriptor {
      created_at: None,
      entries: rows.len(),
      format: ArchiveVolumeFormat::Db,
      modified_at: None,
      output_root_path: PathBuf::new(),
      mount_prefix: String::from("gamedata\\"),
      path: source,
      size_compressed: payload.len() as u64,
      size_real: payload.len() as u64,
    },
    entries: rows,
    blocks: ArchiveBlockTable::default(),
  };

  ArchiveProject::from_volumes(vec![volume], directory.into()).expect("the fixture merges")
}

pub(crate) fn create_temporary_directory(name: &str) -> PathBuf {
  GeneratedResources::create_dir(&format!("unpack/{name}")).expect("temporary directory")
}

/// The name of every file below `directory`, sorted, hidden ones a failed write could leave included.
pub(crate) fn list_files(directory: &Path) -> Vec<String> {
  let mut names: Vec<String> = Vec::new();

  for entry in xrf_fs::read_dir(directory).expect("a directory to list") {
    let path: PathBuf = entry.expect("an entry").path();

    if path.is_dir() {
      names.extend(list_files(&path));
    } else {
      names.push(path.file_name().expect("a name").to_string_lossy().into_owned());
    }
  }

  names.sort();

  names
}

/// Unpacks bounded to `workers`, the way a binary bounds itself.
///
/// The unpack owns no pool of its own, so a test that needs a known width installs one around the call rather than
/// passing a number in. That is not test scaffolding for its own sake — it is the same thing the CLI and the desktop
/// application do, so these tests exercise the arrangement the bound actually relies on instead of one that exists
/// only here.
pub(crate) fn unpack_with<P: AsRef<Path> + Send>(
  workers: NonZeroUsize,
  project: &ArchiveProject,
  destination: P,
) -> XrfResult<ArchiveUnpackResult> {
  unpack_as(workers, project, destination, ArchiveExtractOptions::default())
}

/// Unpacks as [`unpack_with`] does, over the files already there.
pub(crate) fn unpack_forced<P: AsRef<Path> + Send>(
  workers: NonZeroUsize,
  project: &ArchiveProject,
  destination: P,
) -> XrfResult<ArchiveUnpackResult> {
  unpack_as(
    workers,
    project,
    destination,
    ArchiveExtractOptions::default().with_forced(true),
  )
}

fn unpack_as<P: AsRef<Path> + Send>(
  workers: NonZeroUsize,
  project: &ArchiveProject,
  destination: P,
  options: ArchiveExtractOptions,
) -> XrfResult<ArchiveUnpackResult> {
  ExecutionRequest::Workers(workers)
    .resolve()
    .install(|| ArchiveUnpacker::unpack_opt(project, destination, options))
    .expect("the pool starts")
}
