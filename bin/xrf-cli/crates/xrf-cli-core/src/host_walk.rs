use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_fs::walkdir::WalkDir;

/// Files of one kind below a host path, with an error for each directory or entry that could not be read.
///
/// A sweep that skipped them silently would seem to have checked files it never saw. So a link to a file counts as the
/// file, and one who writes there resolves it first; a link to a directory is not followed,
/// and one that leads nowhere is no file.
pub struct HostWalk;

impl HostWalk {
  /// Returns `root` itself when it is a file, else every file below it with `extension`, sorted by name.
  ///
  /// Each directory or entry the walk could not read is an error naming it.
  pub fn files_with(root: &Path, extension: XrayExtension) -> Vec<XrfResult<PathBuf>> {
    Self::files_matching(root, |it| extension.matches_path(it))
  }

  /// Returns `root` itself when it is a file, else every file below it whose path `is_wanted`, sorted by name.
  ///
  /// Each directory or entry the walk could not read is an error naming it.
  pub fn files_matching(root: &Path, is_wanted: impl Fn(&Path) -> bool) -> Vec<XrfResult<PathBuf>> {
    if root.is_file() {
      return vec![Ok(root.to_path_buf())];
    }

    WalkDir::new(root)
      .sort_by_file_name()
      .into_iter()
      .filter_map(|entry| match entry {
        Ok(entry) => (is_wanted(entry.path()) && entry.path().is_file()).then(|| Ok(entry.into_path())),
        Err(error) => {
          let path: String = format_path(error.path().unwrap_or(root)).to_string();
          let kind: std::io::ErrorKind = error.io_error().map_or(std::io::ErrorKind::Other, |error| error.kind());

          Some(Err(XrfError::io(format!("Failed to walk {path}: {error}"), kind)))
        }
      })
      .collect()
  }
}

#[cfg(all(test, unix))]
mod tests {
  use std::os::unix::fs::symlink;
  use std::path::PathBuf;

  use xrf_error::XrfResult;
  use xrf_extension::XrayExtension;
  use xrf_testing::GeneratedResources;

  use super::HostWalk;

  #[test]
  fn lists_a_link_to_a_file_and_neither_enters_one_to_a_directory_nor_lists_one_to_nothing() -> XrfResult {
    let root: PathBuf = GeneratedResources::create_dir("core/host-walk/links")?;

    xrf_fs::create_dir_all(root.join("tree"))?;
    xrf_fs::create_dir_all(root.join("outside"))?;
    xrf_fs::write(root.join("outside/real.ltx"), "")?;
    symlink("../outside/real.ltx", root.join("tree/linked.ltx"))?;
    symlink("../outside", root.join("tree/directory"))?;
    symlink("gone.ltx", root.join("tree/broken.ltx"))?;

    let found: Vec<PathBuf> = HostWalk::files_with(&root.join("tree"), XrayExtension::Ltx)
      .into_iter()
      .collect::<XrfResult<_>>()?;

    assert_eq!(found, [root.join("tree/linked.ltx")]);

    Ok(())
  }
}
