use std::io;
use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
use xrf_fs::format_path;

/// Showing a path in whatever file manager the desktop provides.
pub(crate) struct PathReveal;

impl PathReveal {
  /// Opens the file manager at a directory, or at a file with the file selected.
  ///
  /// # Errors
  ///
  /// Returns an error when the file manager cannot be started.
  #[cfg(target_os = "windows")]
  pub(crate) fn reveal(target: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    let mut command: Command = Command::new("explorer");

    // Written as one raw argument because `explorer` parses `/select,<path>` itself: passed as a normal
    // argument the quoting lands around the whole token and it opens the user's documents instead.
    if target.is_dir() {
      command.raw_arg(format!("\"{}\"", format_path(target)));
    } else {
      command.raw_arg(format!("/select,\"{}\"", format_path(target)));
    }

    // Spawned rather than waited on: `explorer` exits with a failing status even when it opened the
    // window it was asked for, so its result carries no information.
    command.spawn()?;

    Ok(())
  }

  /// Opens the file manager at a directory, or at a file with the file selected.
  ///
  /// # Errors
  ///
  /// Returns an error when the file manager cannot be started.
  #[cfg(target_os = "macos")]
  pub(crate) fn reveal(target: &Path) -> io::Result<()> {
    Command::new("open").arg("-R").arg(target).spawn()?;

    Ok(())
  }

  /// Opens the file manager at a directory, or at the directory holding a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file manager cannot be started.
  #[cfg(all(unix, not(target_os = "macos")))]
  pub(crate) fn reveal(target: &Path) -> io::Result<()> {
    // Selecting the item needs the file manager's own dbus interface, which not every desktop provides,
    // so the containing directory is opened and the file is merely visible in it.
    let directory: &Path = if target.is_dir() {
      target
    } else {
      target.parent().unwrap_or(target)
    };

    Command::new("xdg-open").arg(directory).spawn()?;

    Ok(())
  }
}
