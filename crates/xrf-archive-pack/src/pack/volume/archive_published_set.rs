use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_archive::ArchiveVolumeFormat;
use xrf_error::XrfResult;
use xrf_fs::{DirEntry, ReadDir, format_path};

use crate::pack::config::ArchivePackConfig;

/// Volumes of one named set found in a destination, `<name>.<ext>` and `<name>.<ext><N>`.
///
/// Volumes with another extension of the same format do not count, since packing would not replace them. A volume of
/// the other format is kept separately, because nothing reads a directory holding both formats.
#[derive(Default)]
pub(crate) struct ArchivePublishedSet {
  volumes: Vec<PathBuf>,
  /// First volume by name of another format, from any set.
  other_format: Option<PathBuf>,
}

impl ArchivePublishedSet {
  /// Reads the volumes of this configuration's set from its destination. A missing destination holds none; any other
  /// listing failure is an error.
  pub(crate) fn read(config: &ArchivePackConfig) -> XrfResult<Self> {
    // The name of every volume in the set starts with the name of a single-volume set.
    let prefix: String = config.single_volume_name();
    let entries: ReadDir = match xrf_fs::read_dir(&config.destination) {
      Ok(entries) => entries,
      Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
      Err(error) => return Err(error.into()),
    };

    let format: ArchiveVolumeFormat = config.volume_settings.volume_extension.get_format();
    let mut volumes: Vec<PathBuf> = Vec::new();
    let mut other_format: Option<PathBuf> = None;

    for entry in entries {
      let entry: DirEntry = entry?;

      // A directory named like a volume is not one and must not be removed.
      if !entry.file_type()?.is_file() {
        continue;
      }

      if Self::is_volume_named(&entry.file_name().to_string_lossy(), &prefix) {
        volumes.push(entry.path());
      } else if ArchiveVolumeFormat::of_path(entry.path()).is_some_and(|found| found != format) {
        let path: PathBuf = entry.path();

        // The first by name, because the host lists files in any order.
        other_format = Some(other_format.map_or_else(|| path.clone(), |found| found.min(path.clone())));
      }
    }

    volumes.sort();

    Ok(Self { volumes, other_format })
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.volumes.is_empty()
  }

  pub(crate) fn get_volumes(&self) -> &[PathBuf] {
    &self.volumes
  }

  /// Returns a volume of another format than the configured one, if the destination holds any.
  pub(crate) fn get_other_format(&self) -> Option<&Path> {
    self.other_format.as_deref()
  }

  /// Deletes every volume of the set after a failed run that created them all.
  ///
  /// A volume that cannot be deleted is only logged, so the cleanup does not replace the error of the run.
  pub(crate) fn remove_all(&self) {
    for volume in &self.volumes {
      if let Err(error) = xrf_fs::remove_file(volume) {
        log::warn!(
          "Could not remove '{}' left by a failed archive pack: {error}",
          format_path(volume)
        );
      }
    }
  }

  /// Returns whether a file name is `prefix`, optionally followed by a volume index.
  ///
  /// Compares without ASCII case, as the engine does, and by bytes, so a name that is not ASCII is never split inside a
  /// character.
  fn is_volume_named(file_name: &str, prefix: &str) -> bool {
    let name: &[u8] = file_name.as_bytes();
    let prefix: &[u8] = prefix.as_bytes();

    name.len() >= prefix.len()
      && name[..prefix.len()].eq_ignore_ascii_case(prefix)
      && name[prefix.len()..].iter().all(u8::is_ascii_digit)
  }
}
