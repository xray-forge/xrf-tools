use xrf_fs::format_path;
use xrf_vfs::XrayMount;

/// Formats a mount for the terminal, alike for every command.
pub struct MountDescription;

impl MountDescription {
  /// Formats `mount` as one line: its kind, root path and label.
  pub fn describe(mount: &XrayMount) -> String {
    format!(
      "{} {} ({})",
      mount.get_kind().as_str(),
      format_path(mount.get_source().get_root_path()),
      mount.get_label()
    )
  }
}
