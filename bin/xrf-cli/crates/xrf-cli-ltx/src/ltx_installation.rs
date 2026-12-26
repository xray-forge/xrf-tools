use std::path::Path;

use xrf_cli_core::command::CommandInput;
use xrf_error::XrfResult;
use xrf_vfs::{XrayCachePolicy, XrayMountMode, XraySearch, XraySearchPlan, XrayVfs};

/// Detection and mounting of a game installation, shared by every LTX command.
pub(crate) struct LtxInstallation;

impl LtxInstallation {
  /// Returns the input shared by the LTX commands that read an installation.
  pub(crate) fn input() -> CommandInput {
    CommandInput::path(concat!(
      "Path to a directory with ltx files, or to a game installation root holding fsgame.ltx ",
      "(fsgame_<game>.ltx in an Enhanced Edition)"
    ))
  }

  /// Mounts the installation's declared sources, or returns `None` when `path` is not an installation.
  ///
  /// Only a path directly holding an fsgame file is an installation. A directory inside one, such as
  /// `<install>\gamedata\configs`, stays a directory, so a command never reads or rewrites the whole game by accident.
  ///
  /// # Errors
  ///
  /// Returns an error when an fsgame file is present but cannot be read, decoded, or parsed, or when a declared source
  /// cannot be mounted.
  pub(crate) fn mount(path: &Path) -> XrfResult<Option<XraySearch>> {
    if !XrayMountMode::declares_installation(path) {
      return Ok(None);
    }

    Ok(Some(
      XraySearchPlan::new()
        .with_root_mode(XraySearchPlan::INSTALLATION_STEP, path, XrayMountMode::Installation)?
        .open_in(XrayVfs::new().with_cache_policy(XrayCachePolicy::configs()))?,
    ))
  }
}
