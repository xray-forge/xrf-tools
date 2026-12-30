#![doc = include_str!("../README.md")]

mod access;
mod binary;
mod host_path;
mod source;
mod staging;
mod unpacked;
mod written;

pub use std::fs::{
  DirEntry, File, FileType, Metadata, OpenOptions, Permissions, ReadDir, TryLockError, canonicalize, copy, create_dir,
  create_dir_all, hard_link, metadata, read, read_dir, read_link, read_to_string, remove_dir, remove_dir_all,
  remove_file, rename, set_permissions, symlink_metadata, write,
};

/// Part of an open file, read as a file of its own; clones share the handle.
pub use fileslice::FileSlice;
/// Walks of a directory tree; a module, since [`DirEntry`] here is the standard library's.
pub use walkdir;

pub use crate::access::{open_file, read_file};
pub use crate::binary::read_exact_at;
pub use crate::host_path::{
  HostDestination, HostFileIdentity, HostFileName, HostLinkPolicy, HostRelativePath, format_path, format_path_or,
  format_portable_path, resolve_absolute_path, resolve_file_link,
};
pub use crate::source::{DirectorySource, FileSource};
#[cfg(feature = "staging-faults")]
pub use crate::staging::StagingFaults;
pub use crate::staging::{StagedBatch, StagedFile, StagedTree};
pub use crate::unpacked::UnpackedDirectory;
pub use crate::written::WrittenFiles;
