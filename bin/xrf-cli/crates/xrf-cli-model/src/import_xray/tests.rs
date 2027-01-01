use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Value, json};
use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_error::XrfResult;
use xrf_model_xray_import::fixtures::{BankFixture, PartFixture};
use xrf_testing::GeneratedResources;

use crate::import_xray::ImportXrayCommand;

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
    report["skippedShapes"]["models/weapons/first.glb"]
      .as_array()
      .map(Vec::len),
    Some(1)
  );
  assert_eq!(&xrf_fs::read(written.join("models/weapons/first.glb"))?[..4], b"glTF");
  assert_eq!(xrf_fs::read(written.join("textures/wpn/gun.dds"))?, b"dds");

  // The second model shares the texture that the first run copied.
  assert!(import(&models.join("second.ogf"), &written, &[]).0.is_ok());

  Ok(())
}

#[test]
fn writes_the_clips_of_a_motion_bank_that_a_model_of_the_tree_plays() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/clips")?;
  let written: PathBuf = root.join("written");
  let bank: PathBuf = root.join("tree/meshes/walk_animation.omf");
  let names: Vec<String> = (0..60)
    .flat_map(|it| [format!("walk_{it}"), format!("run_{it}")])
    .collect();
  let names: Vec<&str> = names.iter().map(String::as_str).collect();

  xrf_fs::create_dir_all(root.join("tree/meshes"))?;
  xrf_fs::write(&bank, BankFixture::new(&names).render()?)?;

  let lost: String = get_error(import(&bank, &written, &[]).0);

  assert!(lost.contains("0 of 1 motion bank(s)"), "{lost}");

  xrf_fs::write(
    root.join("tree/meshes/walker.ogf"),
    PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &["walk_animation"])?,
  )?;

  let (verdict, report) = import(&root.join("tree"), &written, &[]);
  let report: Value = report.expect("expect a report");

  assert!(verdict.is_ok());
  assert_eq!((&report["checked"], &report["checkedBanks"]), (&json!(1), &json!(1)));
  assert_eq!((&report["clipFiles"], &report["clips"]), (&json!(2), &json!(120)));
  assert!(written.join("models/walk_animation/run.glb").exists());
  assert!(written.join("models/walker.glb").exists());

  // The refusal separates names as the system does.
  assert!(
    get_error(import(&bank, &written, &[]).0)
      .replace('\\', "/")
      .contains("walk_animation/run.glb")
  );
  assert!(import(&bank, &written, &["--force"]).0.is_ok());

  Ok(())
}

#[test]
fn leaves_out_a_motion_bank_that_has_the_place_of_another_file() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/clash")?;
  let tree: PathBuf = root.join("tree");
  let written: PathBuf = root.join("written");

  xrf_fs::create_dir_all(tree.join("meshes"))?;
  xrf_fs::write(tree.join("meshes/door.omf"), BankFixture::new(&["open"]).render()?)?;
  xrf_fs::write(
    tree.join("meshes/door.ogf"),
    PartFixture::render_model(&[PartFixture::new("wpn\\gun", "models\\model")])?,
  )?;

  let (verdict, report) = import(&tree, &written, &[]);
  let report: Value = report.expect("expect a report of a partly failed run");

  assert!(verdict.is_err());
  assert_eq!((&report["imported"], &report["importedBanks"]), (&json!(1), &json!(0)));
  assert!(
    report["findings"][0]["message"]
      .as_str()
      .is_some_and(|it| it.contains("both be written as models/door.glb"))
  );
  assert!(written.join("models/door.glb").exists());

  Ok(())
}

#[test]
fn removes_the_files_a_bank_no_longer_becomes_but_none_of_another_hand() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/stale")?;
  let meshes: PathBuf = root.join("tree/meshes");
  let written: PathBuf = root.join("written");
  let parts: PathBuf = written.join("models/walk_animation");
  let bank: PathBuf = meshes.join("walk_animation.omf");
  let names: Vec<String> = (0..60)
    .flat_map(|it| [format!("walk_{it}"), format!("run_{it}")])
    .collect();
  let names: Vec<&str> = names.iter().map(String::as_str).collect();

  xrf_fs::create_dir_all(&meshes)?;
  xrf_fs::write(
    meshes.join("walker.ogf"),
    PartFixture::render_model(&[PartFixture::new("wpn\\gun", "models\\model")])?,
  )?;
  xrf_fs::write(&bank, BankFixture::new(&names).render()?)?;

  assert!(import(&bank, &written, &[]).0.is_ok());

  xrf_fs::write(parts.join("mine.glb"), b"mine")?;
  xrf_fs::write(&bank, BankFixture::new(&["walk", "run"]).render()?)?;

  assert!(get_error(import(&bank, &written, &[]).0).contains("walk_animation/run.glb"));
  assert!(!written.join("models/walk_animation.glb").exists());

  let (verdict, report) = import(&bank, &written, &["--force"]);
  let report: Value = report.expect("expect a report");

  assert!(verdict.is_ok());
  assert_eq!(
    report["removed"],
    json!([
      "definitions/models/walk_animation/run.ltx",
      "definitions/models/walk_animation/walk.ltx",
      "models/walk_animation/run.glb",
      "models/walk_animation/walk.glb"
    ])
  );
  assert!(written.join("models/walk_animation.glb").exists());
  assert!(!parts.join("run.glb").exists());
  assert!(parts.join("mine.glb").exists());

  // And back: the one file goes when the bank is written in parts again.
  xrf_fs::write(&bank, BankFixture::new(&names).render()?)?;

  assert!(import(&bank, &written, &["--force"]).0.is_ok());
  assert!(!written.join("models/walk_animation.glb").exists());
  assert!(parts.join("run.glb").exists());

  Ok(())
}

#[test]
fn writes_texts_with_their_arrays_and_replaces_one_form_by_the_other_when_forced() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/format")?;
  let tree: PathBuf = root.join("tree");
  let written: PathBuf = root.join("written");
  let list = || -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(written.join("models"))
      .expect("expect a directory")
      .map(|it| it.expect("expect an entry").file_name().to_string_lossy().into_owned())
      .collect();

    names.sort();
    names
  };

  xrf_fs::create_dir_all(tree.join("meshes"))?;
  xrf_fs::write(
    tree.join("meshes/walk_animation.omf"),
    BankFixture::new(&["walk"]).render()?,
  )?;
  xrf_fs::write(
    tree.join("meshes/walker.ogf"),
    PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &["walk_animation"])?,
  )?;

  assert!(import(&tree, &written, &["--format", "gltf"]).0.is_ok());

  let texts: [&str; 4] = ["walk_animation.bin", "walk_animation.gltf", "walker.bin", "walker.gltf"];

  assert_eq!(list(), texts);
  assert!(xrf_fs::read_to_string(written.join("definitions/models/walker.ltx"))?.contains("walker.gltf"));

  let refused: String = get_error(import(&tree, &written, &[]).0);

  assert!(refused.contains("walker.gltf"), "{refused}");

  assert!(import(&tree, &written, &["--force"]).0.is_ok());
  assert_eq!(list(), ["walk_animation.glb", "walker.glb"]);

  assert!(import(&tree, &written, &["--force", "--format", "gltf"]).0.is_ok());
  assert_eq!(list(), texts);

  Ok(())
}

#[test]
fn writes_definitions_apart_from_the_files_and_one_rig_for_the_models_of_one_bank() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/definitions")?;
  let meshes: PathBuf = root.join("tree/meshes");
  let written: PathBuf = root.join("written/definitions/models");
  let model: Vec<u8> =
    PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &["walk", "lost"])?;

  xrf_fs::create_dir_all(&meshes)?;
  xrf_fs::write(meshes.join("walk.omf"), BankFixture::new(&["walk"]).render()?)?;
  xrf_fs::write(meshes.join("first.ogf"), &model)?;
  xrf_fs::write(meshes.join("second.ogf"), &model)?;

  let (verdict, report) = import(&root.join("tree"), &root.join("written"), &[]);
  let report: Value = report.expect("expect a report");
  let read = |name: &str| xrf_fs::read(written.join(name)).map(|it| String::from_utf8_lossy(&it).into_owned());

  assert!(verdict.is_ok());
  assert_eq!((&report["imported"], &report["rigs"]), (&json!(2), &json!(1)));
  assert_eq!(report["missingBanks"], json!(["lost"]));
  // A mod that replaces the first model leaves the rig to the second.
  assert!(read("first.rig.ltx")?.contains("[rig.first.bones]"));
  assert!(!read("first.ltx")?.contains("[rig."));

  for name in ["first.ltx", "second.ltx"] {
    assert!(read(name)?.contains("\nrig = first\n"));
  }

  assert!(!written.join("second.rig.ltx").exists());
  assert!(read("walk.ltx")?.starts_with("[clip_set.walk]\n"));

  Ok(())
}

#[test]
fn writes_one_file_for_models_that_differ_in_materials_and_keeps_each_that_is_there() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/variants")?;
  let meshes: PathBuf = root.join("tree/meshes");
  let written: PathBuf = root.join("written");
  let render = |texture: &'static str| PartFixture::render_model(&[PartFixture::new(texture, "models\\model")]);
  let read = |name: &str| xrf_fs::read_to_string(written.join("definitions/models").join(name));

  xrf_fs::create_dir_all(&meshes)?;
  xrf_fs::write(meshes.join("guard.ogf"), render("act\\guard")?)?;
  xrf_fs::write(meshes.join("medic.ogf"), render("act\\medic")?)?;

  let (verdict, report) = import(&meshes, &written, &["--format", "gltf"]);
  let report: Value = report.expect("expect a report");
  let text: String = read("medic.ltx")?;

  assert!(verdict.is_ok());
  assert_eq!((&report["imported"], &report["variants"]), (&json!(2), &json!(1)));
  assert!(text.starts_with(
    "[model.medic]\nsource = models\\guard.gltf\nmaterial_remaps.1 = { from = act\\guard\\models.model, to = \
     act\\medic\\models.model }\n"
  ));
  assert!(!written.join("models/medic.gltf").exists());
  assert!(!written.join("models/medic.bin").exists());

  assert!(import(&meshes, &written, &["--format", "gltf", "--force"]).0.is_ok());
  assert_eq!(read("medic.ltx")?, text);

  // Alone it has nothing to share, and a file that is there stays, since models outside the run may use it.
  let alone: &[&str] = &["--format", "gltf", "--force"];

  assert!(import(&meshes.join("medic.ogf"), &written, alone).0.is_ok());
  assert!(read("medic.ltx")?.contains("source = models\\medic.gltf\n"));
  assert_eq!(
    import(&meshes, &written, alone).1.expect("expect a report")["variants"],
    0
  );
  assert!(written.join("models/medic.bin").exists());

  Ok(())
}

#[test]
fn tells_of_models_outside_the_run_whose_file_it_replaces_or_removes() -> XrfResult {
  let root: PathBuf = create_tree("outdated")?;
  let models: PathBuf = root.join("tree/meshes/weapons");
  let written: PathBuf = root.join("written");
  let first: PathBuf = models.join("first.ogf");
  let list = |extra: &[&str], source: &Path| {
    import(source, &written, extra).1.expect("expect a report")["outdatedVariants"].clone()
  };
  let expected: Value = json!({ "models/weapons/first.glb": ["weapons.second"] });

  assert_eq!(list(&[], &models), json!({}));
  assert_eq!(list(&["--force"], &models), json!({}));
  assert_eq!(list(&["--force"], &first), expected);
  assert_eq!(list(&["--force", "--format", "gltf"], &first), expected);
  assert!(!written.join("models/weapons/first.glb").exists());

  Ok(())
}

#[test]
fn keeps_a_rig_that_models_outside_the_run_use() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/partial")?;
  let meshes: PathBuf = root.join("tree/meshes");
  let written: PathBuf = root.join("written");
  let model: Vec<u8> = PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &["walk"])?;

  xrf_fs::create_dir_all(meshes.join("one"))?;
  xrf_fs::create_dir_all(meshes.join("two"))?;
  xrf_fs::write(meshes.join("one/b.ogf"), &model)?;
  xrf_fs::write(meshes.join("two/c.ogf"), &model)?;

  assert!(import(&meshes, &written, &[]).0.is_ok());

  xrf_fs::write(meshes.join("one/a.ogf"), &model)?;

  assert!(import(&meshes.join("one"), &written, &["--force"]).0.is_ok());

  let read = |name: &str| xrf_fs::read_to_string(written.join("definitions/models").join(name));

  assert!(read("two/c.ltx")?.contains("\nrig = one.b\n"));
  assert!(read("one/b.rig.ltx")?.contains("[rig.one.b.bones]"));
  assert!(read("one/a.rig.ltx")?.contains("[rig.one.a.bones]"));

  Ok(())
}

#[test]
fn leaves_out_a_model_whose_definitions_have_the_name_of_another() -> XrfResult {
  let root: PathBuf = create_tree("names")?;
  let models: PathBuf = root.join("tree/meshes/weapons");
  let written: PathBuf = root.join("written");

  for (name, clashing) in [("first.ogf", "gun 1.ogf"), ("second.ogf", "gun_1.ogf")] {
    xrf_fs::write(models.join(clashing), xrf_fs::read(models.join(name))?)?;
    xrf_fs::remove_file(models.join(name))?;
  }

  let (verdict, report) = import(&models, &written, &[]);
  let report: Value = report.expect("expect a report of a partly failed run");

  assert!(verdict.is_err());
  assert_eq!(report["imported"], 1);
  assert!(
    report["findings"][0]["message"]
      .as_str()
      .is_some_and(|it| it.contains("weapons.gun_1") && it.contains("gun 1.ogf"))
  );

  Ok(())
}

#[test]
fn leaves_a_partition_file_of_the_engine_as_it_is() -> XrfResult {
  let root: PathBuf = create_tree("partitions")?;
  let tree: PathBuf = root.join("tree");
  let partitions: PathBuf = tree.join("meshes/weapons/first.ltx");

  xrf_fs::write(&partitions, b"[part_0]\nbip01 =\npartition_name = default\n")?;

  assert!(import(&tree, &tree, &["--force"]).0.is_ok());
  assert!(xrf_fs::read(&partitions)?.starts_with(b"[part_0]"));
  assert!(tree.join("models/weapons/first.glb").exists());

  Ok(())
}

#[test]
fn writes_user_data_beside_the_definitions_and_removes_it_when_the_model_has_none_any_more() -> XrfResult {
  let root: PathBuf = create_tree("user-data")?;
  let written: PathBuf = root.join("written");
  let model: PathBuf = root.join("tree/meshes/weapons/first.ogf");
  let user_data: PathBuf = written.join("definitions/models/weapons/first.user_data.ini");
  let bare: Vec<u8> = xrf_fs::read(&model)?;
  let text: &[u8] = b"[physics]\r\nmass = 5\0";
  let mut ogf: Vec<u8> = bare.clone();

  // The chunk of user data: its id, its size and its bytes.
  ogf.extend(17_u32.to_le_bytes());
  ogf.extend((text.len() as u32).to_le_bytes());
  ogf.extend(text);

  xrf_fs::write(&model, ogf)?;

  let (_, report) = import(&model, &written, &[]);

  assert_eq!(report.expect("expect a report")["userData"], 1);
  assert_eq!(xrf_fs::read(&user_data)?, b"[physics]\r\nmass = 5");

  xrf_fs::write(&model, bare)?;

  assert!(get_error(import(&model, &written, &[]).0).contains("first.user_data.ini"));

  let (_, report) = import(&model, &written, &["--force"]);

  assert_eq!(
    report.expect("expect a report")["removed"],
    json!(["definitions/models/weapons/first.user_data.ini"])
  );
  assert!(!user_data.exists());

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
  assert!(!written.join("models/weapons/first.glb").exists());

  assert!(import(&models, &written, &["--force"]).0.is_ok());
  assert_eq!(xrf_fs::read(&texture)?, b"dds");
  assert!(get_error(import(&models, &written, &[]).0).contains("first.glb"));

  Ok(())
}

#[test]
fn replaces_only_the_files_that_differ() -> XrfResult {
  let root: PathBuf = create_tree("same")?;
  let written: PathBuf = root.join("written");
  let models: PathBuf = root.join("tree/meshes/weapons");
  let model: PathBuf = written.join("models/weapons/first.glb");
  let definitions: PathBuf = written.join("definitions/models/weapons/first.ltx");

  assert!(import(&models, &written, &[]).0.is_ok());

  let text: Vec<u8> = xrf_fs::read(&definitions)?;
  let time: SystemTime = xrf_fs::metadata(&model)?.modified()?;

  xrf_fs::write(&definitions, b"edited")?;

  assert!(import(&models, &written, &["--force"]).0.is_ok());
  assert_eq!(xrf_fs::read(&definitions)?, text);
  assert_eq!(xrf_fs::metadata(&model)?.modified()?, time);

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
  assert!(!written.join("models/weapons/first.glb").exists());
  assert!(written.join("models/weapons/second.glb").exists());

  Ok(())
}

#[test]
fn finds_the_place_of_a_model_by_a_path_that_goes_up() -> XrfResult {
  let root: PathBuf = create_tree("up")?;
  let written: PathBuf = root.join("written");

  xrf_fs::create_dir_all(root.join("tree/meshes/people"))?;

  let (verdict, _) = import(&root.join("tree/meshes/people/../weapons/first.ogf"), &written, &[]);

  assert!(verdict.is_ok());
  assert!(written.join("models/weapons/first.glb").exists());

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

  xrf_fs::create_dir_all(root.join("game/textures/wpn"))?;
  xrf_fs::write(root.join("game/textures/wpn/gun.dds"), b"dds")?;

  let written: PathBuf = root.join("written");
  let game: String = root.join("game").display().to_string();

  assert!(import(&root.join("loose"), &written, &["--root", &game]).0.is_ok());
  assert_eq!(xrf_fs::read(written.join("textures/wpn/gun.dds"))?, b"dds");
  assert!(written.join("models/a/gun.glb").exists());
  assert!(written.join("definitions/models/b/gun.ltx").exists());

  Ok(())
}

#[test]
fn refuses_a_source_that_is_not_there_and_a_root_that_does_not_open() -> XrfResult {
  let root: PathBuf = create_tree("absent")?;
  let models: PathBuf = root.join("tree/meshes");
  let written: PathBuf = root.join("written");
  let lost: String = root.join("lost").display().to_string();
  let archive: String = root.join("textures.db0").display().to_string();

  xrf_fs::write(&archive, b"no archive")?;

  assert!(get_error(import(Path::new(&lost), &written, &[]).0).contains("lost"));
  assert!(get_error(import(&models, &written, &["--root", &lost]).0).contains("No root to search"));
  assert!(get_error(import(&models, &written, &["--root", &archive]).0).contains("does not open"));
  assert!(!written.exists());

  Ok(())
}

#[test]
fn leaves_out_a_model_that_has_the_name_of_the_rig_of_another() -> XrfResult {
  let root: PathBuf = create_tree("rig-name")?;
  let models: PathBuf = root.join("tree/meshes/weapons");
  let written: PathBuf = root.join("written");
  let clashing: PathBuf = models.join("first.rig.ogf");
  let rig: PathBuf = written.join("definitions/models/weapons/first.rig.ltx");

  xrf_fs::write(&clashing, xrf_fs::read(models.join("first.ogf"))?)?;

  let (verdict, report) = import(&models, &written, &[]);
  let report: Value = report.expect("expect a report of a partly failed run");

  assert!(verdict.is_err());
  assert_eq!(report["imported"], 2);
  assert!(
    report["findings"][0]["message"]
      .as_str()
      .is_some_and(|it| it.contains("first.rig.ltx"))
  );
  assert!(xrf_fs::read_to_string(&rig)?.contains("[rig.weapons.first."));

  // Alone it takes the place of the rig, which the run tells.
  let (_, report) = import(&clashing, &written, &["--force"]);

  assert_eq!(
    report.expect("expect a report")["droppedDefinitions"],
    json!(["rig.weapons.first"])
  );

  Ok(())
}

#[test]
fn keeps_a_rig_that_was_joined_into_the_file_of_its_model() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-import-xray/joined-rig")?;
  let meshes: PathBuf = root.join("tree/meshes");
  let written: PathBuf = root.join("written");
  let texts: PathBuf = written.join("definitions/models");
  let model: Vec<u8> = PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &["walk"])?;

  xrf_fs::create_dir_all(&meshes)?;
  xrf_fs::write(meshes.join("b.ogf"), &model)?;

  assert!(import(&meshes, &written, &[]).0.is_ok());

  let text: String = xrf_fs::read_to_string(texts.join("b.ltx"))?;
  let rig: String = xrf_fs::read_to_string(texts.join("b.rig.ltx"))?;

  xrf_fs::write(
    texts.join("b.ltx"),
    format!("{text}\n{rig}\n[model.other]\nsource = models\\b.glb\n"),
  )?;
  xrf_fs::remove_file(texts.join("b.rig.ltx"))?;
  xrf_fs::write(meshes.join("a.ogf"), &model)?;

  let (verdict, report) = import(&meshes, &written, &["--force"]);

  assert!(verdict.is_ok());
  assert_eq!(xrf_fs::read_to_string(texts.join("b.rig.ltx"))?, rig);
  assert_eq!(
    report.expect("expect a report")["droppedDefinitions"],
    json!(["model.other"])
  );

  Ok(())
}
