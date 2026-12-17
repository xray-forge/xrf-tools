//! Pins what the packing-configuration commands read and write, and that neither depends on which format a path names.

use std::path::PathBuf;

use xrf_archive_pack::ArchivePackConfig;
use xrf_editor_core::TauriResult;
use xrf_fs::StagingFaults;
use xrf_testing::GeneratedResources;

use crate::pack::commands::export_pack_config::archives_export_pack_config;
use crate::pack::commands::import_pack_config::archives_import_pack_config;

/// Drive one command to its answer.
fn run<T>(command: impl Future<Output = TauriResult<T>>) -> TauriResult<T> {
  tauri::async_runtime::block_on(command)
}

/// An empty directory of one case's own, since these commands write files.
fn test_directory(name: &str) -> PathBuf {
  let directory: PathBuf = GeneratedResources::path(&format!("archives/pack_config/{name}"));

  let _ = xrf_fs::remove_dir_all(&directory);

  xrf_fs::create_dir_all(&directory).expect("test directory is created");

  directory
}

/// The configuration the editor would hold: per-run fields filled in, so a round trip can prove they stay the form's.
fn open_form() -> ArchivePackConfig {
  let mut config: ArchivePackConfig = ArchivePackConfig::new("C:\\work\\gamedata", "C:\\work\\db", "my_mod");

  config.include_files = vec![String::from("gamemtl.xr")];
  config.exclude_extensions = vec![String::from("*.thm")];

  config
}

fn new_blank_form() -> ArchivePackConfig {
  ArchivePackConfig::new("", "", "gamedata")
}

#[test]
fn writes_and_reads_back_either_format() {
  let directory: PathBuf = test_directory("round_trip");

  for name in ["pack.ltx", "pack.json"] {
    let path: String = directory.join(name).display().to_string();

    run(archives_export_pack_config(&path, open_form())).unwrap_or_else(|error| panic!("{name} is exported: {error}"));

    // Imported over a blank form, the way the editor layers a file onto whatever it already holds.
    let imported: ArchivePackConfig = run(archives_import_pack_config(&path, new_blank_form()))
      .unwrap_or_else(|error| panic!("{name} is imported: {error}"));

    assert_eq!(imported.include_files, open_form().include_files, "{name}");
    assert_eq!(imported.exclude_extensions, open_form().exclude_extensions, "{name}");
    assert_eq!(
      imported.volume_settings.header,
      open_form().volume_settings.header,
      "{name}"
    );

    // The file carries the rules; the form keeps the paths and the volume name it was opened with.
    assert_eq!(imported.source, PathBuf::from(""), "{name}");
    assert_eq!(imported.name, "gamedata", "{name}");
  }
}

#[test]
fn both_formats_carry_the_same_rules() {
  let directory: PathBuf = test_directory("equivalent");
  let ltx: String = directory.join("pack.ltx").display().to_string();
  let json: String = directory.join("pack.json").display().to_string();

  run(archives_export_pack_config(&ltx, open_form())).expect("ltx exports");
  run(archives_export_pack_config(&json, open_form())).expect("json exports");

  let from_ltx: ArchivePackConfig = run(archives_import_pack_config(&ltx, new_blank_form())).expect("ltx imports");
  let from_json: ArchivePackConfig = run(archives_import_pack_config(&json, new_blank_form())).expect("json imports");

  assert_eq!(from_ltx.include_files, from_json.include_files);
  assert_eq!(from_ltx.exclude_extensions, from_json.exclude_extensions);
  assert_eq!(from_ltx.include_directories, from_json.include_directories);
  assert_eq!(from_ltx.exclude_directories, from_json.exclude_directories);
  assert_eq!(from_ltx.volume_settings.header, from_json.volume_settings.header);
}

#[test]
fn refuses_a_path_whose_extension_names_no_format() {
  let directory: PathBuf = test_directory("unsupported");
  let path: String = directory.join("pack.txt").display().to_string();

  let exported: String =
    run(archives_export_pack_config(&path, open_form())).expect_err("an unsupported destination is refused");

  assert!(exported.contains(".ltx") && exported.contains(".json"), "{exported}");
  assert!(!PathBuf::from(&path).exists(), "a refused export writes nothing");

  // The contents would parse as LTX; the name is what decides, so the reader is never guessed from bytes.
  xrf_fs::write(&path, "[include_files]\ngamemtl.xr\n").expect("a configuration is written under the wrong name");

  let imported: String =
    run(archives_import_pack_config(&path, open_form())).expect_err("an unsupported source is refused");

  assert!(imported.contains(".ltx") && imported.contains(".json"), "{imported}");
}

#[test]
fn keeps_the_previous_configuration_when_an_export_is_refused() {
  let directory: PathBuf = test_directory("refused");

  for name in ["pack.ltx", "pack.json"] {
    let path: PathBuf = directory.join(name);

    xrf_fs::write(&path, b"previous").expect("previous configuration is written");

    // The write over the existing file fails as a full device would, in either format.
    StagingFaults::fail_next_write();

    assert!(
      run(archives_export_pack_config(&path.display().to_string(), open_form())).is_err(),
      "{name}"
    );
    assert_eq!(
      xrf_fs::read(&path).expect("previous is readable"),
      b"previous",
      "{name}"
    );
  }
}
