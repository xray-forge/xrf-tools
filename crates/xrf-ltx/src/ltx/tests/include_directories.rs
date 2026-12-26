//! Includes resolve against the directory of the file that names them, whatever the working directory is.

use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::dialect::LtxStandardDialect;
use crate::ltx::Ltx;

#[test]
fn a_directory_is_taken_from_either_separator() {
  assert_eq!(Ltx::directory_of("configs\\system.ltx"), "configs");
  assert_eq!(Ltx::directory_of("configs/system.ltx"), "configs");
  assert_eq!(Ltx::directory_of("C:/x/y/system.ltx"), "C:/x/y");
  assert_eq!(Ltx::directory_of("C:\\x\\y\\system.ltx"), "C:\\x\\y");
  assert_eq!(Ltx::directory_of("/x/y/system.ltx"), "/x/y");

  // A Windows caller passing a forward-slashed root produces mixed separators.
  assert_eq!(Ltx::directory_of("C:\\x/y\\system.ltx"), "C:\\x/y");
  assert_eq!(Ltx::directory_of("C:/x\\y/system.ltx"), "C:/x\\y");

  assert_eq!(Ltx::directory_of("system.ltx"), "");
}

fn write_including_tree(root: &Path) -> XrfResult<PathBuf> {
  xrf_fs::create_dir_all(root.join("misc"))?;
  xrf_fs::write(root.join("misc").join("nested.ltx"), "[nested]\nkey = value\n")?;

  let entry: PathBuf = root.join("system.ltx");

  xrf_fs::write(&entry, "#include \"misc\\nested.ltx\"\n")?;

  Ok(entry)
}

#[test]
fn a_filesystem_root_finds_what_it_includes_from_anywhere() -> XrfResult {
  let root: PathBuf = GeneratedResources::path("include_directories/from_anywhere");
  let entry: PathBuf = write_including_tree(&root)?;

  // Forward-slashed, as the CLI passes a path.
  let resolved: Ltx =
    Ltx::read_from_file_with_dialect(entry.to_string_lossy().replace('\\', "/"), &LtxStandardDialect)?;

  assert_eq!(
    resolved.get_from("nested", "key"),
    Some("value"),
    "an included section to survive a read by filesystem path"
  );

  xrf_fs::remove_dir_all(&root)?;

  Ok(())
}

#[test]
fn a_wildcard_include_resolves_in_the_same_directory() -> XrfResult {
  let root: PathBuf = GeneratedResources::path("include_directories/wildcard");

  xrf_fs::create_dir_all(root.join("items"))?;
  xrf_fs::write(root.join("items").join("w_first.ltx"), "[first]\na = 1\n")?;
  xrf_fs::write(root.join("items").join("w_second.ltx"), "[second]\nb = 2\n")?;

  let entry: PathBuf = root.join("system.ltx");

  xrf_fs::write(&entry, "#include \"items\\w_*.ltx\"\n")?;

  let resolved: Ltx =
    Ltx::read_from_file_with_dialect(entry.to_string_lossy().replace('\\', "/"), &LtxStandardDialect)?;

  assert_eq!(resolved.get_from("first", "a"), Some("1"));
  assert_eq!(resolved.get_from("second", "b"), Some("2"));

  xrf_fs::remove_dir_all(&root)?;

  Ok(())
}

#[test]
fn an_include_two_directories_deep_resolves_against_its_own_parent() -> XrfResult {
  let root: PathBuf = GeneratedResources::path("include_directories/nested");

  xrf_fs::create_dir_all(root.join("a").join("b"))?;
  xrf_fs::write(root.join("a").join("b").join("leaf.ltx"), "[leaf]\nkey = deep\n")?;
  // The middle file includes its own sibling, so the middle file's directory counts, not the root's.
  xrf_fs::write(root.join("a").join("middle.ltx"), "#include \"b\\leaf.ltx\"\n")?;

  let entry: PathBuf = root.join("system.ltx");

  xrf_fs::write(&entry, "#include \"a\\middle.ltx\"\n")?;

  let resolved: Ltx =
    Ltx::read_from_file_with_dialect(entry.to_string_lossy().replace('\\', "/"), &LtxStandardDialect)?;

  assert_eq!(resolved.get_from("leaf", "key"), Some("deep"));

  xrf_fs::remove_dir_all(&root)?;

  Ok(())
}

#[test]
fn a_config_read_by_path_records_its_real_directory() -> XrfResult {
  let root: PathBuf = GeneratedResources::path("include_directories/recorded");
  let entry: PathBuf = write_including_tree(&root)?;
  let forward: String = entry.to_string_lossy().replace('\\', "/");

  let resolved: Ltx = Ltx::read_from_file_with_dialect(&forward, &LtxStandardDialect)?;

  // `pack-equipment` resolves the `~` gamedata marker by joining `..` onto this directory.
  assert_eq!(
    resolved
      .get_directory()
      .map(|it| it.to_string_lossy().replace('\\', "/")),
    Some(Ltx::directory_of(&forward).replace('\\', "/")),
    "the recorded directory to be the file's own parent"
  );
  assert_ne!(resolved.get_directory().map(PathBuf::as_path), Some(Path::new("")));

  xrf_fs::remove_dir_all(&root)?;

  Ok(())
}
