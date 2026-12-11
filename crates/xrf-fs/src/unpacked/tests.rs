use std::fs;
use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};
use xrf_testing::{GeneratedResources, TestSkip};

use crate::unpacked::UnpackedDirectory;

#[test]
fn reads_back_the_files_it_wrote_whatever_the_case_of_their_names() -> XrfResult {
  let path: PathBuf = GeneratedResources::create_dir("unpacked_directory/round_trip")?;
  let mut directory: UnpackedDirectory = UnpackedDirectory::new(&path);

  directory.insert("header.ltx", b"[header]".to_vec());
  directory.insert("tables.gct", vec![0, 1, 2]);
  directory.write_to_path(&path)?;
  fs::rename(path.join("header.ltx"), path.join("Header.LTX"))?;
  fs::create_dir_all(path.join("nested"))?;
  fs::write(path.join("notes.txt"), "to do")?;

  assert_eq!(
    UnpackedDirectory::read_from_path(&path, |name| name != "notes.txt")?,
    directory
  );

  Ok(())
}

#[test]
fn names_a_missing_file_and_a_missing_directory() -> XrfResult {
  let path: PathBuf = GeneratedResources::create_dir("unpacked_directory/missing")?;
  let missing: XrfError = UnpackedDirectory::new("particles.xr")
    .read("header.ltx")
    .expect_err("the directory is empty");

  assert!(matches!(missing, XrfError::Io { .. }), "{missing:?}");
  assert!(missing.to_string().contains("particles.xr/header.ltx"), "{missing}");
  assert!(matches!(
    UnpackedDirectory::read_from_path(&path.join("absent"), |_| true),
    Err(XrfError::Io { .. })
  ));

  Ok(())
}

#[test]
fn refuses_two_files_whose_names_differ_only_in_case() -> XrfResult {
  let path: PathBuf = GeneratedResources::create_dir("unpacked_directory/case")?;

  fs::write(path.join("header.ltx"), "[header]")?;
  fs::write(path.join("Header.ltx"), "[header]")?;

  if fs::read_dir(&path)?.count() < 2 {
    TestSkip::report("the host's names ignore case");

    return Ok(());
  }

  assert!(UnpackedDirectory::read_from_path(&path, |_| true).is_err());

  Ok(())
}
