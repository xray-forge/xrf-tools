use std::path::{Path, PathBuf};
use std::time::Duration;

use xrf_archive::{ArchiveFileDescriptor, ArchiveOpenVolumes, ArchiveProject};
use xrf_collections::HashMap;
use xrf_collections::hash_map::Entry;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostDestination, HostRelativePath, StagedFile, format_path, resolve_file_link};
use xrf_vfs::XrayLogicalPath;

use crate::path::{is_same_name, parse_host_relative, relative_to_prefix};
use crate::unpack::{
  ArchiveExtractDirectoryResult, ArchiveExtractOptions, ArchiveExtractResult, ArchiveUnpackResult, TreeEntry,
  TreeWriteSummary, TreeWriter,
};

/// Writes the contents of an archive project to a directory.
pub struct ArchiveUnpacker;

impl ArchiveUnpacker {
  /// Writes every file of the project below a destination root.
  pub fn unpack<P: AsRef<Path>>(project: &ArchiveProject, destination: P) -> XrfResult<ArchiveUnpackResult> {
    Self::unpack_opt(project, destination, ArchiveExtractOptions::default())
  }

  /// Writes every file of the project below a destination root, with the given run options.
  pub fn unpack_opt<P: AsRef<Path>>(
    project: &ArchiveProject,
    destination: P,
    options: ArchiveExtractOptions,
  ) -> XrfResult<ArchiveUnpackResult> {
    let destination: HostDestination = HostDestination::new(destination.as_ref(), options.link_policy);
    let job = &options.job;

    destination.create_root()?;

    // One handle per volume serves every worker, because reads are by position and share no cursor.
    let volumes: ArchiveOpenVolumes<'_> = project.open_volumes()?;

    let entries: Vec<TreeEntry<&ArchiveFileDescriptor>> = Self::resolve_entries(project)
      .into_iter()
      .map(|descriptor| {
        Ok(TreeEntry {
          source: descriptor,
          relative: Self::build_relative_path(volumes.get_unpack_root_of(descriptor)?, descriptor)?,
          is_directory: descriptor.is_directory,
        })
      })
      .collect::<XrfResult<Vec<TreeEntry<&ArchiveFileDescriptor>>>>()?;

    let summary: TreeWriteSummary = Self::write_entries(&destination, &volumes, &entries, &options)?;

    Ok(Self::describe_result(
      project,
      destination.get_root(),
      &summary,
      job.elapsed(),
    ))
  }

  /// Writes every archived file under one directory below a destination root.
  pub fn extract_directory<P: AsRef<Path>>(
    project: &ArchiveProject,
    prefix: &str,
    destination: P,
  ) -> XrfResult<ArchiveExtractDirectoryResult> {
    Self::extract_directory_opt(project, prefix, destination, ArchiveExtractOptions::default())
  }

  /// Writes every archived file under one directory below a destination root, with the given run options.
  pub fn extract_directory_opt<P: AsRef<Path>>(
    project: &ArchiveProject,
    prefix: &str,
    destination: P,
    options: ArchiveExtractOptions,
  ) -> XrfResult<ArchiveExtractDirectoryResult> {
    let normalized: String = ArchiveExtractDirectoryResult::normalize_prefix(prefix);
    let destination: HostDestination = HostDestination::new(destination.as_ref(), options.link_policy);

    destination.create_root()?;

    let volumes: ArchiveOpenVolumes<'_> = project.open_volumes()?;

    // Selected before anything is written, so the progress total is known.
    let selected: Vec<TreeEntry<&ArchiveFileDescriptor>> = Self::resolve_entries(project)
      .into_iter()
      .filter_map(|descriptor| relative_to_prefix(&descriptor.name, &normalized).map(|relative| (descriptor, relative)))
      .map(|(descriptor, relative)| {
        Ok(TreeEntry {
          source: descriptor,
          relative: parse_host_relative(relative)?,
          is_directory: descriptor.is_directory,
        })
      })
      .collect::<XrfResult<Vec<TreeEntry<&ArchiveFileDescriptor>>>>()?;

    if selected.is_empty() {
      return Err(XrfError::not_found(format!(
        "Cannot extract '{normalized}' - no files in the archive are under it."
      )));
    }

    let summary: TreeWriteSummary = Self::write_entries(&destination, &volumes, &selected, &options)?;

    Ok(ArchiveExtractDirectoryResult::of_summary(
      normalized,
      destination.get_root(),
      &summary,
    ))
  }

  /// Writes one archived file to an exact path, following a link there. An existing file is replaced only after the new
  /// one is whole and its checksum matches.
  ///
  /// `name` is matched exactly first, then without case and with either separator.
  pub fn extract_file<P: AsRef<Path>>(
    project: &ArchiveProject,
    name: &str,
    destination: P,
  ) -> XrfResult<ArchiveExtractResult> {
    let descriptor: &ArchiveFileDescriptor = project
      .find_file(name)
      .or_else(|| Self::find_file_in_any_spelling(project, name))
      .ok_or_else(|| XrfError::not_found(format!("Cannot extract '{name}' - no such file in the archive.")))?;

    if descriptor.is_directory {
      return Err(XrfError::invalid(format!(
        "Cannot extract '{}' as a file - it is a directory record.",
        descriptor.name
      )));
    }

    if let Some(parent) = destination.as_ref().parent() {
      xrf_fs::create_dir_all(parent)?;
    }

    // Opens only the volume holding the entry.
    let volume: ArchiveOpenVolumes<'_> = project.open_volume_of(descriptor)?;

    let target: PathBuf = resolve_file_link(destination.as_ref())?;

    StagedFile::stage_with(&target, &StagedFile::name_sibling(&target, "tmp")?, |file| {
      volume.write_verified(file, descriptor)
    })?
    .publish()?;

    Ok(ArchiveExtractResult {
      name: descriptor.name.to_string(),
      destination: format_path(destination.as_ref()).to_string(),
      size: descriptor.size_real,
    })
  }

  /// Finds the file the engine resolves for `name`, whatever its case and separators.
  fn find_file_in_any_spelling<'a>(project: &'a ArchiveProject, name: &str) -> Option<&'a ArchiveFileDescriptor> {
    project
      .list_files()
      .filter(|descriptor| !descriptor.is_directory && is_same_name(&descriptor.name, name))
      .max_by_key(|descriptor| descriptor.get_precedence())
  }

  /// Returns every directory record and the file the engine resolves for each path, sorted from lowest to highest
  /// precedence.
  fn resolve_entries(project: &ArchiveProject) -> Vec<&ArchiveFileDescriptor> {
    let mut resolved: Vec<&ArchiveFileDescriptor> = Vec::with_capacity(project.count_names());
    let mut winners: HashMap<String, &ArchiveFileDescriptor> = HashMap::new();

    for descriptor in project.list_files() {
      if descriptor.is_directory {
        resolved.push(descriptor);

        continue;
      }

      // A name the engine cannot address is kept as it is, and refused later as a host path.
      let identity: String =
        XrayLogicalPath::normalize(&descriptor.name).unwrap_or_else(|_| descriptor.name.to_string());

      match winners.entry(identity) {
        Entry::Vacant(slot) => {
          slot.insert(descriptor);
        }
        Entry::Occupied(mut slot) => {
          if descriptor.get_precedence() > slot.get().get_precedence() {
            slot.insert(descriptor);
          }
        }
      }
    }

    resolved.extend(winners.into_values());

    // Two entries can still land in one host file, such as those of a volume without metadata and of one at
    // `$fs_root$\`. The writer keeps the last, so the engine's winner must come last.
    resolved.sort_by_key(|descriptor| descriptor.get_precedence());

    resolved
  }

  /// Writes the selected entries, reading each payload from its volume.
  fn write_entries(
    destination: &HostDestination,
    volumes: &ArchiveOpenVolumes<'_>,
    entries: &[TreeEntry<&ArchiveFileDescriptor>],
    options: &ArchiveExtractOptions,
  ) -> XrfResult<TreeWriteSummary> {
    TreeWriter::write(destination, entries, options, |descriptor, target| {
      volumes.write_verified(target, descriptor)?;

      Ok(descriptor.size_real)
    })
  }

  fn describe_result(
    project: &ArchiveProject,
    destination: &Path,
    summary: &TreeWriteSummary,
    unpacked_at: Duration,
  ) -> ArchiveUnpackResult {
    ArchiveUnpackResult {
      archives: project
        .list_archives()
        .iter()
        .map(|it| format_path(&it.path).to_string())
        .collect(),
      destination: format_path(destination).to_string(),
      duration: unpacked_at,
      outcome: summary.outcome,
      files_total: project.count_names(),
      files_unpacked: summary.files,
      prepare_duration: summary.prepared_at,
      unpack_duration: unpacked_at.saturating_sub(summary.prepared_at),
      unpacked_size: summary.bytes,
    }
  }

  /// Returns the path of an entry relative to a destination root: its authored name under its volume's unpack root.
  fn build_relative_path(unpack_root: &Path, descriptor: &ArchiveFileDescriptor) -> XrfResult<HostRelativePath> {
    Ok(parse_host_relative(&unpack_root.to_string_lossy())?.join_path(&parse_host_relative(&descriptor.authored_name)?))
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xrf_archive::ArchiveFileDescriptor;

  use super::ArchiveUnpacker;

  #[test]
  fn an_entry_lands_under_its_volumes_root_as_a_real_tree() {
    let descriptor: ArchiveFileDescriptor = ArchiveFileDescriptor::new(0, "configs\\system.ltx".into(), 0, 0, 0);

    assert_eq!(
      ArchiveUnpacker::build_relative_path(Path::new("gamedata\\"), &descriptor)
        .expect("safe archive path")
        .as_path(),
      PathBuf::from("gamedata").join("configs").join("system.ltx")
    );
  }
}
