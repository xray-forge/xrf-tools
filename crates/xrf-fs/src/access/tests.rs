use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_testing::{GeneratedResources, TestSkip};

use crate::access::{open_file, read_file};
use crate::host_path::format_path;

const FAILURE: &str = "Test file was not read";

/// The kind of the IO error an open and a read of `path` both answer, whose text must name the file and its kind.
fn read_failure_kind(path: &Path) -> ErrorKind {
  let opened: XrfError = open_file(path, FAILURE).expect_err("the file does not open");
  let read: XrfError = read_file(path, FAILURE).expect_err("the file does not read");

  assert_eq!(opened.to_string(), read.to_string());
  assert!(
    opened
      .to_string()
      .starts_with(&format!("IO error: {FAILURE}: {}, error: ", format_path(path))),
    "{opened}"
  );

  match (opened, read) {
    (XrfError::Io { kind, .. }, XrfError::Io { kind: read_kind, .. }) => {
      assert_eq!(kind, read_kind);

      kind
    }
    failures => panic!("not IO errors: {failures:?}"),
  }
}

/// A path that is there and that this process may not open: a directory on Windows, a file of no permissions on Unix.
/// None where the process may open it all the same, as root may.
fn create_unreadable(directory: &Path) -> XrfResult<Option<PathBuf>> {
  let path: PathBuf = directory.join("unreadable");

  #[cfg(unix)]
  {
    use std::os::unix::fs::PermissionsExt;

    fs::write(&path, "held")?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000))?;
  }

  #[cfg(not(unix))]
  fs::create_dir(&path)?;

  Ok(fs::File::open(&path).is_err().then_some(path))
}

#[test]
fn tells_a_missing_file_from_an_unreadable_one() -> XrfResult {
  let directory: PathBuf = GeneratedResources::create_dir("file_access/failures")?;

  assert_eq!(read_failure_kind(&directory.join("absent.txt")), ErrorKind::NotFound);

  match create_unreadable(&directory)? {
    Some(unreadable) => assert_eq!(read_failure_kind(&unreadable), ErrorKind::PermissionDenied),
    None => TestSkip::report("this process opens a file of no permissions"),
  }

  Ok(())
}

#[test]
fn reads_a_file_whole() -> XrfResult {
  let path: PathBuf = GeneratedResources::create_dir("file_access/whole")?.join("held.txt");

  fs::write(&path, "held")?;

  assert_eq!(read_file(&path, FAILURE)?, b"held");
  assert_eq!(open_file(&path, FAILURE)?.metadata()?.len(), 4);

  Ok(())
}
