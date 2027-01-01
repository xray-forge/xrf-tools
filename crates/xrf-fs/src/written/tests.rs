use std::fs;
use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_testing::GeneratedTree;

use crate::written::WrittenFiles;

fn holding(case: &str, names: &[&str]) -> XrfResult<PathBuf> {
  Ok(GeneratedTree::fill_with(&format!("output/{case}"), names, "")?)
}

fn names(paths: &[PathBuf], directory: &Path) -> Vec<String> {
  paths
    .iter()
    .map(|path| {
      path
        .strip_prefix(directory)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
    })
    .collect()
}

#[test]
fn lets_a_run_write_where_none_of_its_files_is_there() -> XrfResult {
  let directory: PathBuf = holding("free", &["readme.txt"])?;
  let outputs: WrittenFiles = WrittenFiles::new(&directory)
    .with_files(["level", "level.geom"])
    .with_family("lmap#");

  outputs.ensure_free(false)?;

  assert!(outputs.find_existing()?.is_empty());
  assert!(
    WrittenFiles::new(&directory.join("missing"))
      .with_file("level")
      .find_existing()?
      .is_empty(),
    "a missing directory holds nothing"
  );

  Ok(())
}

#[test]
fn refuses_unforced_a_file_there_in_any_case_and_names_it() -> XrfResult {
  let directory: PathBuf = holding("clash", &["Level.Geom", "terrain/Terrain_Lm.dds"])?;
  let outputs: WrittenFiles = WrittenFiles::new(&directory).with_files(["level.geom", "terrain\\terrain_lm.dds"]);
  let error: String = outputs
    .ensure_free(false)
    .expect_err("a file of the run is there")
    .to_string();

  assert!(
    error.contains("writes (Level.Geom, terrain") && error.contains("Terrain_Lm.dds)"),
    "{error}"
  );
  assert_eq!(error.matches("clash").count(), 1, "{error}");
  assert_eq!(
    names(&outputs.find_existing()?, &directory),
    ["Level.Geom", "terrain/Terrain_Lm.dds"]
  );

  outputs.ensure_free(true)?;

  Ok(())
}

#[test]
fn tells_before_a_run_whether_its_directory_takes_files_and_leaves_none() -> XrfResult {
  let directory: PathBuf = holding("writable", &["file"])?;

  WrittenFiles::new(&directory).ensure_writable()?;
  WrittenFiles::new(&directory.join("missing/below")).ensure_writable()?;

  for taken in ["file", "file/below"] {
    let error: String = WrittenFiles::new(&directory.join(taken))
      .ensure_writable()
      .expect_err("a file is there")
      .to_string();

    assert!(error.contains("file is not a directory"), "{taken}: {error}");
  }

  assert_eq!(fs::read_dir(&directory)?.count(), 1, "only the file that was there");

  Ok(())
}

#[cfg(unix)]
#[test]
fn refuses_a_run_whose_directory_is_read_only() -> XrfResult {
  use std::os::unix::fs::PermissionsExt;

  let directory: PathBuf = holding("read_only", &["file"])?;

  fs::set_permissions(&directory, fs::Permissions::from_mode(0o555))?;

  let refused: XrfResult = WrittenFiles::new(&directory.join("missing")).ensure_writable();

  fs::set_permissions(&directory, fs::Permissions::from_mode(0o755))?;

  assert!(refused.is_err());

  Ok(())
}

#[cfg(windows)]
#[test]
fn refuses_unforced_a_file_that_the_disk_finds_by_another_name() -> XrfResult {
  let directory: PathBuf = holding("other_name", &["out.dds"])?;

  assert!(
    WrittenFiles::of_path(&directory.join("out.dds."))
      .ensure_free(false)
      .is_err()
  );
  assert!(
    WrittenFiles::of_path(&directory.join("other.dds."))
      .ensure_free(false)
      .is_ok()
  );

  Ok(())
}

#[test]
fn owns_the_one_file_or_directory_a_path_names() -> XrfResult {
  let directory: PathBuf = holding("one_path", &["All.spawn", "unpacked/header.bin"])?;

  assert_eq!(
    names(
      &WrittenFiles::of_path(&directory.join("all.spawn")).find_existing()?,
      &directory
    ),
    ["All.spawn"]
  );
  assert_eq!(
    names(
      &WrittenFiles::of_path(&directory.join("UNPACKED")).find_existing()?,
      &directory
    ),
    ["unpacked"]
  );
  assert!(
    WrittenFiles::of_path(&directory.join("test.spawn"))
      .ensure_free(false)
      .is_ok()
  );

  Ok(())
}

#[test]
fn finds_each_named_file_in_any_case_in_the_order_named() -> XrfResult {
  let directory: PathBuf = holding("each", &["Terrain/Terrain_Lm.dds", "level.geom"])?;
  let found: Vec<Option<PathBuf>> = WrittenFiles::new(&directory)
    .with_files(["LEVEL.GEOM", "missing.dds", "terrain\\terrain_lm.dds"])
    .with_family("level")
    .find_each()?;

  assert_eq!(
    found,
    [
      Some(directory.join("level.geom")),
      None,
      Some(directory.join("Terrain").join("Terrain_Lm.dds"))
    ]
  );

  Ok(())
}

// `cargo test` runs in the crate's own directory.
#[test]
fn owns_a_bare_file_name_in_the_working_directory() -> XrfResult {
  let outputs: WrittenFiles = WrittenFiles::of_path(Path::new("cargo.toml"));

  assert_eq!(outputs.find_existing()?, [PathBuf::from("Cargo.toml")]);
  assert!(
    outputs
      .ensure_free(false)
      .expect_err("the manifest is there")
      .to_string()
      .contains(". already holds what this run writes (Cargo.toml)")
  );

  Ok(())
}

#[test]
fn counts_a_familys_members_as_the_runs_own() -> XrfResult {
  let directory: PathBuf = holding(
    "family",
    &[
      "LMAP#2_1.dds",
      "lmap#1_1.dds",
      "lmap.txt",
      "Meshes/BRKBL#1.ogf",
      "meshes.txt",
      "Test_Level/spawn.part",
    ],
  )?;
  let outputs: WrittenFiles = WrittenFiles::new(&directory)
    .with_family("lmap#")
    .with_family("meshes/brkbl#")
    .with_family("test_level/");

  assert_eq!(
    names(&outputs.find_existing()?, &directory),
    [
      "lmap#1_1.dds",
      "LMAP#2_1.dds",
      "Meshes/BRKBL#1.ogf",
      "Test_Level/spawn.part"
    ]
  );
  assert!(outputs.ensure_free(false).is_err());

  Ok(())
}

#[test]
fn removes_only_its_own_files_it_did_not_write_this_time() -> XrfResult {
  let directory: PathBuf = holding("stale", &["level", "lmap#1_1.dds", "lmap#2_1.dds", "notes.txt"])?;
  let outputs: WrittenFiles = WrittenFiles::new(&directory).with_file("level").with_family("lmap#");
  // A write over an existing file on Windows keeps the case the file system holds.
  let removed: Vec<PathBuf> = outputs.remove_stale(&[directory.join("LEVEL"), directory.join("lmap#1_1.dds")])?;

  assert_eq!(names(&removed, &directory), ["lmap#2_1.dds"]);
  assert!(directory.join("level").is_file());
  assert!(directory.join("notes.txt").is_file());

  Ok(())
}

// A written path spelled from another base cannot be told from a stale file.
#[test]
fn refuses_to_remove_against_a_written_path_outside_its_directory() -> XrfResult {
  let directory: PathBuf = holding("elsewhere", &["level", "lmap#1_1.dds"])?;
  let outputs: WrittenFiles = WrittenFiles::new(&directory).with_family("lmap#");

  assert!(outputs.remove_stale(&[PathBuf::from("lmap#1_1.dds")]).is_err());
  assert!(directory.join("lmap#1_1.dds").is_file());

  Ok(())
}
