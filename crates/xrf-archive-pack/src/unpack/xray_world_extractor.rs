use std::io::Write;
use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostDestination, StagedFile, format_path, resolve_file_link};
use xrf_vfs::{XrayAsset, XrayMountedEntry, XraySearch};

use crate::path::{parse_host_relative, relative_to_prefix};
use crate::unpack::{
  ArchiveExtractDirectoryResult, ArchiveExtractOptions, ArchiveExtractResult, TreeEntry, TreeWriteSummary, TreeWriter,
};

/// Writes the files a mounted world resolves to a directory.
pub struct XrayWorldExtractor;

impl XrayWorldExtractor {
  /// Writes every file the world resolves under one directory below a destination root.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when nothing resolves under the prefix, and any read or write error.
  pub fn extract_directory<P: AsRef<Path>>(
    search: &XraySearch,
    prefix: &str,
    destination: P,
  ) -> XrfResult<ArchiveExtractDirectoryResult> {
    Self::extract_directory_opt(search, prefix, destination, ArchiveExtractOptions::default())
  }

  /// Writes every file the world resolves under one directory below a destination root, with the given run options.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when nothing resolves under the prefix, and any read or write error.
  pub fn extract_directory_opt<P: AsRef<Path>>(
    search: &XraySearch,
    prefix: &str,
    destination: P,
    options: ArchiveExtractOptions,
  ) -> XrfResult<ArchiveExtractDirectoryResult> {
    let normalized: String = ArchiveExtractDirectoryResult::normalize_prefix(prefix);
    let destination: HostDestination = HostDestination::new(destination.as_ref(), options.link_policy);

    destination.create_root()?;

    // Selected before anything is written, so the progress total is known.
    let selected: Vec<TreeEntry<XrayMountedEntry>> = search
      .list_entries()
      .into_iter()
      .filter_map(|entry| {
        relative_to_prefix(entry.get_logical_path(), &normalized)
          .map(ToOwned::to_owned)
          .map(|relative| (entry, relative))
      })
      .map(|(entry, relative)| {
        Ok(TreeEntry {
          source: entry,
          relative: parse_host_relative(&relative)?,
          is_directory: false,
        })
      })
      .collect::<XrfResult<Vec<TreeEntry<XrayMountedEntry>>>>()?;

    if selected.is_empty() {
      return Err(XrfError::not_found(format!(
        "Cannot extract '{normalized}' - nothing in this installation resolves under it."
      )));
    }

    let summary: TreeWriteSummary = TreeWriter::write(&destination, &selected, &options, |entry, target| {
      let bytes: Vec<u8> = search.read_verified_asset(&entry.asset)?;

      target.write_all(&bytes)?;

      Ok(bytes.len() as u64)
    })?;

    Ok(ArchiveExtractDirectoryResult::of_summary(
      normalized,
      destination.get_root(),
      &summary,
    ))
  }

  /// Writes the file the world resolves for one engine path to an exact host path.
  ///
  /// # Errors
  ///
  /// Returns a not-found error when nothing resolves the path, and any read or write error.
  pub fn extract_file<P: AsRef<Path>>(
    search: &XraySearch,
    name: &str,
    destination: P,
  ) -> XrfResult<ArchiveExtractResult> {
    let asset: XrayAsset = search
      .find(name)?
      .ok_or_else(|| XrfError::not_found(format!("Cannot extract '{name}' - nothing here resolves it.")))?;

    let bytes: Vec<u8> = search.read_verified_asset(&asset)?;

    // The caller chose this path, so a link there is followed. The file is staged, so a failed write keeps the old one.
    resolve_file_link(destination.as_ref())
      .and_then(|target| StagedFile::write_creating_directories(&target, &bytes))
      .map_err(|error| {
        XrfError::io(
          format!("Failed to write '{}': {error}", format_path(destination.as_ref())),
          error.kind(),
        )
      })?;

    Ok(ArchiveExtractResult {
      name: asset.get_logical_path().as_str().to_string(),
      destination: format_path(destination.as_ref()).to_string(),
      size: bytes.len() as u64,
    })
  }
}
