#![expect(unsafe_code, reason = "asks for a linked library no file of which is there")]

use std::io::ErrorKind;
use std::path::Path;

use crate::process_library::ProcessLibrary;

#[test]
fn refuses_a_linked_library_that_is_not_there() {
  // SAFETY: no such file exists, so no code of it runs.
  let loaded = unsafe { ProcessLibrary::load_linked(Path::new("xrf-no-such-library"), c"xrf_no_such_symbol") };

  assert!(loaded.is_err());
}

#[cfg(unix)]
#[test]
fn accepts_a_library_loaded_with_the_process() {
  // SAFETY: nothing is loaded here; the C library is part of every process.
  let loaded = unsafe { ProcessLibrary::load_linked(Path::new("libc"), c"malloc") };

  assert!(loaded.is_ok(), "{loaded:?}");
}

#[cfg(windows)]
#[test]
fn loads_a_system_library_by_name() {
  let loaded = ProcessLibrary::load_system("version.dll");

  assert!(loaded.is_ok(), "{loaded:?}");
}

#[test]
fn refuses_a_system_library_that_is_not_there() {
  assert!(ProcessLibrary::load_system("xrf-no-such-library.dll").is_err());
}

#[test]
fn refuses_a_path_as_a_system_library() {
  for path in ["C:\\Windows\\System32\\version.dll", "../version.dll", "C:version.dll"] {
    let error = ProcessLibrary::load_system(path).expect_err("a path is refused");

    assert_eq!(error.kind(), ErrorKind::InvalidInput, "{path}");
  }
}
