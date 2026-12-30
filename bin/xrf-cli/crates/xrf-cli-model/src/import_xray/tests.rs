use std::path::{Path, PathBuf};

use serde_json::Value;
use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_error::XrfResult;
use xrf_model_xray_import::fixtures::PartFixture;
use xrf_testing::GeneratedResources;

use crate::import_xray::ImportXrayCommand;
use crate::import_xray::model_tree_import::ModelTreeImport;

/// Creates a tree with two models of one texture, and returns its root.
fn create_tree(name: &str) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("model-import-xray/{name}"))?;
  let model: Vec<u8> = PartFixture::render_model(&[PartFixture::new("wpn\\gun", "models\\model")])?;

  xrf_fs::create_dir_all(root.join("tree/meshes/weapons"))?;
  xrf_fs::create_dir_all(root.join("tree/textures/wpn"))?;
  xrf_fs::write(root.join("tree/textures/wpn/gun.dds"), b"dds")?;
  xrf_fs::write(root.join("tree/meshes/weapons/first.ogf"), &model)?;
  xrf_fs::write(root.join("tree/meshes/weapons/second.ogf"), &model)?;

  Ok(root)
}

fn import(source: &Path, destination: &Path, extra: &[&str]) -> (CommandResult, Option<Value>) {
  let mut arguments: Vec<String> = vec![
    String::from("import-xray"),
    source.display().to_string(),
    String::from("--dest"),
    destination.display().to_string(),
    String::from("--json"),
  ];

  arguments.extend(extra.iter().map(|it| String::from(*it)));

  run_command_with_result(&ImportXrayCommand, &arguments)
}

fn get_error(verdict: CommandResult) -> String {
  match verdict {
    Ok(()) => panic!("Expect the import to fail"),
    Err(error) => error.to_string(),
  }
}

#[test]
fn writes_models_and_their_textures_as_a_tree_and_keeps_a_texture_it_already_wrote() -> XrfResult {
  let root: PathBuf = create_tree("tree")?;
  let written: PathBuf = root.join("written");
  let models: PathBuf = root.join("tree/meshes/weapons");
  let (first, report) = import(&models.join("first.ogf"), &written, &[]);

  assert!(first.is_ok());

  let report: Value = report.expect("expect a report");

  assert_eq!(report["textures"], 1);
  assert_eq!(report["shapes"], 1);
  assert_eq!(
    report["skippedShapes"]["meshes/weapons/first.glb"]
      .as_array()
      .map(Vec::len),
    Some(1)
  );
  assert_eq!(&xrf_fs::read(written.join("meshes/weapons/first.glb"))?[..4], b"glTF");
  assert_eq!(xrf_fs::read(written.join("textures/wpn/gun.dds"))?, b"dds");

  // The second model shares the texture that the first run copied.
  assert!(import(&models.join("second.ogf"), &written, &[]).0.is_ok());

  Ok(())
}

#[test]
fn replaces_a_model_or_an_edited_texture_only_when_forced() -> XrfResult {
  let root: PathBuf = create_tree("forced")?;
  let written: PathBuf = root.join("written");
  let models: PathBuf = root.join("tree/meshes/weapons");
  let texture: PathBuf = written.join("textures/wpn/gun.dds");

  xrf_fs::create_dir_all(written.join("textures/wpn"))?;
  xrf_fs::write(&texture, b"edited")?;

  assert!(get_error(import(&models, &written, &[]).0).contains("textures/wpn/gun.dds"));
  assert!(!written.join("meshes/weapons/first.glb").exists());

  assert!(import(&models, &written, &["--force"]).0.is_ok());
  assert_eq!(xrf_fs::read(&texture)?, b"dds");
  assert!(get_error(import(&models, &written, &[]).0).contains("first.glb"));

  Ok(())
}

#[test]
fn writes_the_other_models_when_one_does_not_read() -> XrfResult {
  let root: PathBuf = create_tree("broken")?;
  let written: PathBuf = root.join("written");
  let models: PathBuf = root.join("tree/meshes/weapons");

  xrf_fs::write(models.join("first.ogf"), b"broken")?;

  let (verdict, report) = import(&models, &written, &[]);
  let report: Value = report.expect("expect a report of a partly failed run");

  assert!(get_error(verdict).contains("imported 1 of 2"));
  assert_eq!(report["imported"], 1);
  assert!(
    report["findings"][0]["source"]
      .as_str()
      .is_some_and(|it| it.ends_with("first.ogf"))
  );
  assert!(!written.join("meshes/weapons/first.glb").exists());
  assert!(written.join("meshes/weapons/second.glb").exists());

  Ok(())
}

#[test]
fn keeps_models_of_no_tree_apart_as_they_lie_below_the_input() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/loose")?;
  let model: Vec<u8> = PartFixture::render_model(&[PartFixture::new("wpn\\gun", "models\\model")])?;

  for place in ["loose/a", "loose/b"] {
    xrf_fs::create_dir_all(root.join(place))?;
    xrf_fs::write(root.join(place).join("gun.ogf"), &model)?;
  }

  let written: PathBuf = root.join("written");

  assert!(import(&root.join("loose"), &written, &[]).0.is_ok());
  assert!(written.join("meshes/a/gun.glb").exists());
  assert!(written.join("meshes/b/gun.glb").exists());

  Ok(())
}

#[test]
fn refuses_two_models_of_one_place_naming_both() {
  let files: Vec<PathBuf> = vec![
    PathBuf::from("/tree/meshes/Gun.ogf"),
    PathBuf::from("/tree/meshes/gun.ogf"),
  ];
  let error: String =
    ModelTreeImport::place_models(files, Path::new("/tree"), Some(Path::new("/tree")), &mut Vec::new())
      .err()
      .expect("expect the models to be refused")
      .to_string();

  assert!(error.contains("Gun.ogf") && error.contains("gun.ogf"), "{error}");
}

#[test]
fn refuses_a_source_or_a_root_that_is_not_there() -> XrfResult {
  let root: PathBuf = create_tree("absent")?;
  let models: PathBuf = root.join("tree/meshes");
  let written: PathBuf = root.join("written");
  let lost: String = root.join("lost").display().to_string();

  assert!(get_error(import(Path::new(&lost), &written, &[]).0).contains("lost"));
  assert!(get_error(import(&models, &written, &["--root", &lost]).0).contains("No root to search"));

  Ok(())
}
