use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor};
use xrf_error::{XrfError, XrfResult};
use xrf_utils::format_path;
use xrf_vfs::XrayVfs;

use crate::patch::world::ArchivePatchRole;

/// Entry point a volume set needs for a patch over it to override anything.
pub(crate) struct ArchivePatchEntryPoint;

impl ArchivePatchEntryPoint {
  /// Refuses a mounted world with a volume not registered at the gamedata root, judged by
  /// `ArchiveDescriptor::mount_prefix`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming each offending volume and where it registers.
  pub(crate) fn require_gamedata(vfs: &XrayVfs, role: ArchivePatchRole) -> XrfResult {
    let gamedata: ArchiveDataRoot = ArchiveDataRoot::default();
    let wrong: Vec<String> = vfs
      .get_mounts()
      .iter()
      .flat_map(|mount| mount.get_source().list_volumes())
      .filter(|volume| !gamedata.is_mounted_at(&volume.mount_prefix))
      .map(Self::describe)
      .collect();

    if wrong.is_empty() {
      return Ok(());
    }

    Err(XrfError::new_invalid_error(format!(
      "{} {role} volume(s) do not register at '{}\\{}\\': {}. A patch is one volume set declaring one entry point, so \
       entries registering elsewhere would be compared against the wrong file and overridden at the wrong path.",
      wrong.len(),
      ArchiveDescriptor::FS_ROOT_ALIAS,
      ArchiveDescriptor::GAMEDATA_DIRECTORY,
      wrong.join(", ")
    )))
  }

  fn describe(volume: &ArchiveDescriptor) -> String {
    let path: String = format_path(&volume.path).to_string();

    // A prefix without a trailing separator reads like the right directory, so say what it does instead.
    if !volume.mount_prefix.is_empty() && !volume.mount_prefix.ends_with('\\') {
      return format!(
        "'{path}' registers at '{}\\{}', which runs into every entry name for want of a trailing '\\'",
        ArchiveDescriptor::FS_ROOT_ALIAS,
        volume.mount_prefix
      );
    }

    format!(
      "'{path}' registers at '{}\\{}'",
      ArchiveDescriptor::FS_ROOT_ALIAS,
      volume.mount_prefix
    )
  }
}
