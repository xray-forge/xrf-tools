use xrf_archive::ArchiveDescriptor;
use xrf_error::{XrfError, XrfResult};
use xrf_utils::format_path;
use xrf_vfs::XrayVfs;

use crate::patch::world::ArchivePatchRole;

/// Where a volume set must register for a patch over it to override anything.
///
/// Every archive of every shipped release registers there: all sixty-eight of Anomaly's volumes, and the default the
/// engine's own `res/fsgame.ltx` writes. An entry point is per-volume while a patch is one volume set declaring one
/// entry point, so a side registering somewhere else would be compared against the wrong file and overridden at the
/// wrong path.
pub(crate) struct ArchivePatchEntryPoint;

impl ArchivePatchEntryPoint {
  /// Refuse a mounted world holding a volume that does not register its entries at the gamedata root itself.
  ///
  /// Judged by where each volume registers (`ArchiveDescriptor::mount_prefix`) rather than by the unpack root its header
  /// spells: `$fs_root$\` and a volume without metadata both unpack at the root, while only the second registers in
  /// gamedata.
  ///
  /// Every offender is named. The fix is to repack that volume or leave it out, and neither is possible without
  /// knowing which one it is.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming each volume and where it registers.
  pub(crate) fn require_gamedata(vfs: &XrayVfs, role: ArchivePatchRole) -> XrfResult {
    let wrong: Vec<String> = vfs
      .get_mounts()
      .iter()
      .flat_map(|mount| mount.get_source().list_volumes())
      .filter(|volume| !volume.is_mounted_at_gamedata())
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
