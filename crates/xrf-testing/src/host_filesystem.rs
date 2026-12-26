use std::ffi::OsString;
use std::io::Result as IoResult;
use std::path::Path;

use crate::test_skip::TestSkip;

/// Filesystem features that depend on the host, for path and tree-walk tests: links, non-Unicode names, Windows path
/// literals and unlistable directories.
pub struct HostFilesystem;

impl HostFilesystem {
  /// Links `link` to an existing directory, returning `false` after reporting a skip when the host refuses.
  ///
  /// A Windows symlink needs developer mode or the create-symlink privilege, so an account without them gets a
  /// junction, which redirects a traversal the same way.
  pub fn link_directory(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let result: IoResult<()> = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let result: IoResult<()> =
      std::os::windows::fs::symlink_dir(target, link).or_else(|_| Self::link_junction(target, link));

    Self::report_link(result, link)
  }

  /// Links `link` to an existing file, returning `false` after reporting a skip when the host refuses.
  ///
  /// There is no junction for a file, so a Windows account without the symlink privilege skips.
  pub fn link_file(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let result: IoResult<()> = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let result: IoResult<()> = std::os::windows::fs::symlink_file(target, link);

    Self::report_link(result, link)
  }

  /// Converts a Windows path such as `C:\rawdata\levels` to the host's form: unchanged on Windows, `/rawdata/levels`
  /// elsewhere.
  ///
  /// Use it to test code that splits host paths with `Path`, which splits on `\` only on Windows. X-Ray logical paths
  /// are `\`-separated on every host and do not need it.
  pub fn host_path(windows: &str) -> String {
    if cfg!(windows) {
      return String::from(windows);
    }

    let rooted: &str = windows.split_once(':').map_or(windows, |(_, rest)| rest);

    rooted.replace('\\', "/")
  }

  /// Returns a file name the host accepts and `Path::to_str` refuses.
  ///
  /// On Unix it is invalid UTF-8, as in a mod tree named in CP1251; on Windows it is an unpaired surrogate. NTFS
  /// refuses to create the latter, so a test that writes the file needs `cfg(unix)`.
  pub fn non_unicode_file_name() -> OsString {
    #[cfg(unix)]
    {
      use std::os::unix::ffi::OsStringExt;

      OsString::from_vec(vec![0xD0, 0x9C, 0xFF, 0xD4])
    }

    #[cfg(windows)]
    {
      use std::os::windows::ffi::OsStringExt;

      OsString::from_wide(&[0x041C, 0xD83D, 0x043E])
    }
  }

  /// Makes `directory` unlistable for the running account, returning whether that took effect.
  ///
  /// `root` ignores a zero mode, so there the skip is reported and the test should return.
  pub fn deny_listing(directory: &Path) -> bool {
    Self::set_listing_denied(directory, true);

    if xrf_fs::read_dir(directory).is_ok() {
      TestSkip::report(format_args!(
        "'{}' stays readable for the account running this",
        directory.display()
      ));

      Self::allow_listing(directory);

      return false;
    }

    true
  }

  /// Reverts [`Self::deny_listing`], so the tree can be removed.
  pub fn allow_listing(directory: &Path) {
    Self::set_listing_denied(directory, false);
  }

  #[cfg(unix)]
  fn set_listing_denied(directory: &Path, is_denied: bool) {
    use std::os::unix::fs::PermissionsExt;

    let mode: u32 = if is_denied { 0o000 } else { 0o755 };

    xrf_fs::set_permissions(directory, xrf_fs::Permissions::from_mode(mode)).expect("directory mode");
  }

  /// Adds or removes a deny entry for the running account, since Windows has no mode bits.
  ///
  /// A failure is ignored: a filesystem without access lists stays readable, which the caller checks.
  #[cfg(windows)]
  fn set_listing_denied(directory: &Path, is_denied: bool) {
    use std::process::{Command, Stdio};

    let user: String = std::env::var("USERNAME").expect("the running account");
    let rule: [String; 2] = if is_denied {
      [String::from("/deny"), format!("{user}:(RD)")]
    } else {
      [String::from("/remove:d"), user]
    };

    let _ = Command::new("icacls")
      .arg(directory)
      .args(rule)
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .status();
  }

  /// Creates a junction with one raw argument, because `cmd` re-parses the line and both paths may hold spaces.
  #[cfg(windows)]
  fn link_junction(target: &Path, link: &Path) -> IoResult<()> {
    use std::io::Error as IoError;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, ExitStatus, Stdio};

    let status: ExitStatus = Command::new("cmd")
      .raw_arg(format!("/C mklink /J \"{}\" \"{}\"", link.display(), target.display()))
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .status()?;

    if status.success() {
      Ok(())
    } else {
      Err(IoError::other(format!("mklink /J exited with {status}")))
    }
  }

  fn report_link(result: IoResult<()>, link: &Path) -> bool {
    match result {
      Ok(()) => true,
      Err(error) => {
        TestSkip::report(format_args!(
          "this host cannot create the link '{}': {error}",
          link.display()
        ));

        false
      }
    }
  }
}
