use std::io;
use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
use xrf_fs::format_path;

/// Reveals a path in the system's file manager.
pub(crate) struct PathReveal;

impl PathReveal {
  /// Opens a directory in Explorer, or the directory of a file with the file selected.
  ///
  /// # Errors
  ///
  /// Returns an error when Explorer cannot be started.
  #[cfg(target_os = "windows")]
  pub(crate) fn reveal(target: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    let mut command: Command = Command::new("explorer");

    // One raw argument, because `explorer` parses `/select,<path>` itself. A normal argument is quoted as a whole, and
    // `explorer` then opens the user's documents instead.
    if target.is_dir() {
      command.raw_arg(format!("\"{}\"", format_path(target)));
    } else {
      command.raw_arg(format!("/select,\"{}\"", format_path(target)));
    }

    // Not waited for: `explorer` exits with a failing status even when it opened the window.
    command.spawn()?;

    Ok(())
  }

  /// Selects a file or directory in Finder.
  ///
  /// # Errors
  ///
  /// Returns an error when Finder cannot be started.
  #[cfg(target_os = "macos")]
  pub(crate) fn reveal(target: &Path) -> io::Result<()> {
    Command::new("open").arg("-R").arg(target).spawn()?;

    Ok(())
  }

  /// Opens a directory in the file manager, or the directory that contains a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file manager cannot be started.
  #[cfg(all(unix, not(target_os = "macos")))]
  pub(crate) fn reveal(target: &Path) -> io::Result<()> {
    // Selecting the file needs a D-Bus interface that not every desktop provides, so only its directory is opened.
    let directory: &Path = if target.is_dir() {
      target
    } else {
      target.parent().unwrap_or(target)
    };

    Command::new("xdg-open").arg(directory).spawn()?;

    Ok(())
  }
}
