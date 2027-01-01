use std::path::PathBuf;

use serde_json::{Value, json};
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_error::XrfResult;

use crate::link_textures::LinkTexturesCommand;
use crate::model_tree_fixture::ModelTreeFixture;

/// Puts a picture of one colour into the model.
fn embed(tree: &ModelTreeFixture, colour: [u8; 4]) -> XrfResult {
  let path: PathBuf = tree.root.join("../picture.png");

  ModelTreeFixture::write_picture(&path, colour)?;
  tree.embed(&xrf_fs::read_file(&path, "Picture was not read")?)
}

fn link(tree: &ModelTreeFixture, extra: &[&str]) -> Value {
  let mut arguments: Vec<String> = vec![
    String::from("link-textures"),
    tree.root.display().to_string(),
    String::from("--json"),
  ];

  arguments.extend(extra.iter().map(|it| String::from(*it)));

  let (verdict, report) = run_command_with_result(&LinkTexturesCommand, &arguments);

  assert!(verdict.is_ok());

  report.expect("Expect a report")
}

#[test]
fn replaces_a_picture_by_a_reference_and_leaves_the_rest_as_it_was() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-link-textures/plain")?;
  let path: PathBuf = tree.root.join(ModelTreeFixture::MODEL);
  let (_, before) = ModelTreeFixture::split(&xrf_fs::read_file(&path, "Model was not read")?);

  embed(&tree, [200, 100, 50, 255])?;

  let embedded: Vec<u8> = xrf_fs::read_file(&path, "Model was not read")?;

  assert_eq!(link(&tree, &["--dry-run"])["linked"], 1);
  assert_eq!(xrf_fs::read_file(&path, "Model was not read")?, embedded);

  let report: Value = link(&tree, &[]);
  let (document, after) = ModelTreeFixture::split(&xrf_fs::read_file(&path, "Model was not read")?);

  assert_eq!((&report["linked"], &report["checked"]), (&json!(1), &json!(2)));
  assert_eq!(
    document["images"],
    json!([{ "name": "gun", "uri": "../textures/wpn/gun.png" }])
  );
  assert_eq!(after, before);

  assert_eq!(link(&tree, &[])["changed"], json!({}));

  Ok(())
}

#[test]
fn writes_nothing_at_all_in_a_dry_run() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-link-textures/dry")?;
  let models: PathBuf = tree.root.join("models");

  embed(&tree, [200, 100, 50, 255])?;

  let before: std::fs::Permissions = xrf_fs::metadata(&models)?.permissions();
  let mut locked: std::fs::Permissions = before.clone();

  // Not even a file for a moment, which a directory that cannot be written refuses.
  locked.set_readonly(true);
  std::fs::set_permissions(&models, locked)?;

  let report: Value = link(&tree, &["--dry-run"]);

  std::fs::set_permissions(&models, before)?;

  assert_eq!((&report["linked"], &report["failed"]), (&json!(1), &json!({})));

  Ok(())
}

#[test]
fn keeps_a_picture_that_was_painted_on() -> XrfResult {
  // The second has the texture's colours, and only its alpha was painted.
  for (name, colour) in [("colour", [200, 100, 90, 255]), ("alpha", [200, 100, 50, 0])] {
    let tree: ModelTreeFixture = ModelTreeFixture::create(&format!("model-link-textures/painted-{name}"))?;
    let path: PathBuf = tree.root.join(ModelTreeFixture::MODEL);

    embed(&tree, colour)?;

    let embedded: Vec<u8> = xrf_fs::read_file(&path, "Model was not read")?;
    let report: Value = link(&tree, &[]);

    assert_eq!(report["linked"], 0, "{name}");
    assert!(
      report["kept"][ModelTreeFixture::MODEL][0]
        .as_str()
        .is_some_and(|it| it.contains("looks different")),
      "{report}"
    );
    assert_eq!(xrf_fs::read_file(&path, "Model was not read")?, embedded, "{name}");
  }

  Ok(())
}

#[test]
fn replaces_an_opaque_picture_of_a_texture_with_alpha() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-link-textures/opaque")?;

  ModelTreeFixture::write_picture(&tree.root.join("textures/wpn/gun.png"), [200, 100, 50, 30])?;
  embed(&tree, [200, 100, 50, 255])?;

  assert_eq!(link(&tree, &[])["linked"], 1);

  Ok(())
}

#[test]
fn counts_references_to_textures_of_another_root() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-link-textures/elsewhere")?;
  let game: PathBuf = tree.root.join("../game");

  embed(&tree, [200, 100, 50, 255])?;
  xrf_fs::create_dir_all(&game)?;
  std::fs::rename(tree.root.join("textures"), game.join("textures"))?;

  let report: Value = link(&tree, &["--root", &game.display().to_string()]);

  assert_eq!((&report["linked"], &report["elsewhere"]), (&json!(1), &json!(1)));

  Ok(())
}

#[test]
fn tells_of_a_picture_that_is_written_as_text() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-link-textures/text")?;

  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    document["images"] = json!([{ "uri": "data:image/png;base64,AAAA" }]);
  })?;

  let report: Value = link(&tree, &[]);

  assert_eq!(report["changed"], json!({}));
  assert_eq!(
    report["kept"][ModelTreeFixture::MODEL].as_array().map(Vec::len),
    Some(1)
  );

  Ok(())
}

#[test]
fn replaces_references_to_copies_beside_a_text_and_names_those_left() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-link-textures/beside")?;
  let copy: PathBuf = tree.root.join("models/gun.png");
  let path: PathBuf = tree.split_model(|document| {
    document["images"] = json!([{ "uri": "gun.png", "mimeType": "image/png" }]);
    document["textures"] = json!([{ "source": 0 }]);
    document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": 0 });
  })?;
  let arrays: Vec<u8> = xrf_fs::read(path.with_extension("bin"))?;

  ModelTreeFixture::write_picture(&copy, [200, 100, 90, 255])?;

  assert_eq!(link(&tree, &[])["linked"], 0);

  ModelTreeFixture::write_picture(&copy, [200, 100, 50, 255])?;

  let report: Value = link(&tree, &[]);
  let document: Value = serde_json::from_slice(&xrf_fs::read(&path)?).expect("Expect a glTF document");

  assert_eq!(report["linked"], 1);
  assert_eq!(report["unused"], json!({ "models/walker.gltf": ["gun.png"] }));
  assert_eq!(document["images"], json!([{ "uri": "../textures/wpn/gun.png" }]));
  assert_eq!(xrf_fs::read(path.with_extension("bin"))?, arrays);
  assert!(copy.is_file());
  assert_eq!(link(&tree, &[])["changed"], json!({}));

  Ok(())
}

#[test]
fn names_a_file_once_and_only_when_no_picture_left_is_in_it() -> XrfResult {
  for (name, other, unused) in [
    ("same", "gun", json!({ "models/walker.gltf": ["gun.png"] })),
    ("missing", "gone", json!({})),
  ] {
    let tree: ModelTreeFixture = ModelTreeFixture::create(&format!("model-link-textures/twice-{name}"))?;

    tree.split_model(|document| {
      let mut second: Value = document["materials"][0].clone();

      second["name"] = Value::from(second["name"].as_str().expect("Expect a name").replace("gun", other));
      second["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": 1 });
      document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": 0 });
      document["materials"]
        .as_array_mut()
        .expect("Expect materials")
        .push(second);
      document["images"] = json!([{ "uri": "gun.png" }, { "uri": "./gun.png" }]);
      document["textures"] = json!([{ "source": 0 }, { "source": 1 }]);
    })?;
    ModelTreeFixture::write_picture(&tree.root.join("models/gun.png"), [200, 100, 50, 255])?;

    let report: Value = link(&tree, &["--dry-run"]);

    assert_eq!(report["unused"], unused, "{report}");
  }

  Ok(())
}

#[test]
fn refuses_to_change_arrays_that_another_file_keeps_its_own_in() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-link-textures/shared")?;

  embed(&tree, [200, 100, 50, 255])?;

  let path: PathBuf = tree.split_model(|_| {})?;
  let other: PathBuf = tree.root.join("other/other.gltf");
  let buffer: PathBuf = path.with_extension("bin");
  let before: Vec<u8> = xrf_fs::read(&buffer)?;
  // The other file is not of the run.
  let arguments: [String; 3] = [
    String::from("link-textures"),
    path.display().to_string(),
    String::from("--json"),
  ];

  xrf_fs::create_dir_all(tree.root.join("other"))?;
  xrf_fs::write(
    &other,
    json!({ "asset": { "version": "2.0" }, "buffers": [{ "uri": "../models/walker.bin", "byteLength": 4 }] })
      .to_string(),
  )?;

  let (verdict, report) = run_command_with_result(&LinkTexturesCommand, &arguments);
  let report: Value = report.expect("Expect a report");

  assert!(verdict.is_err());
  assert!(
    report["failed"]["models/walker.gltf"]
      .as_str()
      .is_some_and(|it| it.contains("other.gltf keeps its arrays in walker.bin too")),
    "{report}"
  );
  assert_eq!(xrf_fs::read(&buffer)?, before);

  xrf_fs::remove_file(&other)?;
  // A link to the model is the model.
  #[cfg(unix)]
  std::os::unix::fs::symlink("walker.gltf", path.with_file_name("alias.gltf"))?;

  let report: Value = link(&tree, &[]);

  assert_eq!(
    (&report["checked"], &report["linked"]),
    (&json!(2), &json!(1)),
    "{report}"
  );
  assert!(xrf_fs::read(&buffer)?.len() < before.len());

  Ok(())
}
