use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::XrayVfs;

use crate::patch::world::ArchivePatchRole;

/// Check of where the volumes of a side register, since a patch can override only entries under gamedata.
pub(crate) struct ArchivePatchEntryPoint;

impl ArchivePatchEntryPoint {
  /// Refuses a mounted side with a volume whose `ArchiveDescriptor::mount_prefix` is not the gamedata root.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming each such volume and where it registers.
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

    Err(XrfError::invalid(format!(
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

    // A prefix without a trailing separator looks correct, so the message explains the problem.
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
