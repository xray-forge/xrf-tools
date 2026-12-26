//! Tests of host names that an archive can or cannot store.

use xrf_archive::ArchiveProject;

use crate::pack::ArchivePacker;
use crate::pack::tests::fixtures::{CONFIG, create_config, open, pack, read};

#[test]
fn keeps_names_the_engine_can_read() {
  let name: &str = "configs\\текст\\диалог.ltx";
  let (_, destination) = pack("keeps_names_the_engine_can_read", &[(name, CONFIG)], |_| {});
  let project: ArchiveProject = open(&destination);

  // The reader decodes names as Windows-1251.
  assert_eq!(read(&project, name), CONFIG);
}

#[test]
fn refuses_a_name_it_cannot_encode() {
  let (config, _) = create_config("refuses_a_name_it_cannot_encode", &[("configs\\ロゴ.ltx", CONFIG)]);

  assert!(ArchivePacker::pack(&config).is_err());
}

/// A Unix file name is bytes, so a valid file may have no archive name.
#[test]
#[cfg(target_os = "linux")]
fn refuses_a_source_file_whose_host_name_is_not_valid_unicode() {
  use std::ffi::OsStr;
  use std::os::unix::ffi::OsStrExt;

  let (config, destination) = create_config(
    "refuses_a_source_file_whose_host_name_is_not_valid_unicode",
    &[("configs\\system.ltx", CONFIG)],
  );

  xrf_fs::write(
    config.source.join("configs").join(OsStr::from_bytes(b"broken\xff.ltx")),
    CONFIG,
  )
  .expect("source file");

  assert!(
    ArchivePacker::pack(&config).is_err(),
    "a file with no archive name is reported rather than dropped"
  );
  assert!(!destination.exists(), "and nothing is published");
}
