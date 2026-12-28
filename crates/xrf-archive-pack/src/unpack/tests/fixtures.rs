//! Synthetic archive projects for the unpack tests.

use std::io::Write;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use xray_archive::ArchiveCompressor;
use xrf_archive::{
  ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject, ArchiveVolumeContents,
  ArchiveVolumeFormat,
};
use xrf_error::XrfResult;
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedResources;

use crate::unpack::{ArchiveExtractOptions, ArchiveUnpackResult, ArchiveUnpacker};

pub(crate) struct Entry {
  name: &'static str,
  contents: &'static [u8],
  /// Whether the payload is stored LZO-compressed.
  is_compressed: bool,
  /// Whether the recorded checksum is wrong, as in a volume damaged after packing.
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

  /// Creates an uncompressed entry with a wrong checksum, which fails only after all its bytes are copied.
  pub(crate) fn damaged(name: &'static str, contents: &'static [u8]) -> Self {
    Self {
      name,
      contents,
      is_compressed: false,
      is_damaged: true,
    }
  }
}

/// Writes the entries one after another into a volume file and returns the project describing them.
pub(crate) fn create_project(directory: &Path, entries: &[Entry]) -> ArchiveProject {
  let source: PathBuf = directory.join("files.db0");

  let mut payload: Vec<u8> = Vec::new();
  let mut rows: Vec<ArchiveFileDescriptor> = Vec::with_capacity(entries.len());

  // Rows keep the order of the entries, as in a volume's name table.
  for entry in entries {
    let offset: u64 = payload.len() as u64;

    // A compressed entry stores fewer bytes than it unpacks to.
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

  // Entries refer to their volume by position, so the project must describe it.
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

/// Lists the names of all files below `directory`, sorted, including hidden ones a failed write may leave.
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

/// Unpacks on a pool of `workers`.
///
/// The unpacker has no pool of its own and runs on the one the caller installs, as the CLI and the desktop application
/// do.
pub(crate) fn unpack_with<P: AsRef<Path> + Send>(
  workers: NonZeroUsize,
  project: &ArchiveProject,
  destination: P,
) -> XrfResult<ArchiveUnpackResult> {
  unpack_as(workers, project, destination, ArchiveExtractOptions::default())
}

/// Unpacks like [`unpack_with`], replacing files already there.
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
