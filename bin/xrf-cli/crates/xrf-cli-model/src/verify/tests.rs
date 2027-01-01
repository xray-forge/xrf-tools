use std::path::{Component, Path, PathBuf};

use serde_json::{Value, json};
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_error::XrfResult;
use xrf_image::{PngFile, Rgba, RgbaImage};

use crate::model_tree_fixture::ModelTreeFixture;
use crate::verify::VerifyCommand;

/// What the check says of one place.
#[derive(Debug, PartialEq)]
struct Found {
  rule: String,
  subject: String,
  message: String,
}

/// Checks a path in the tree, and returns what is found, by rule.
fn verify(tree: &ModelTreeFixture, path: &str) -> Vec<Found> {
  verify_over(tree, path, &[])
}

/// Checks a path in the tree, which lies over `roots`.
fn verify_over(tree: &ModelTreeFixture, path: &str, roots: &[&ModelTreeFixture]) -> Vec<Found> {
  let mut arguments: Vec<String> = vec![
    String::from("verify"),
    tree.root.join(path).display().to_string(),
    String::from("--json"),
  ];

  for it in roots {
    arguments.extend([String::from("--root"), it.root.display().to_string()]);
  }

  let (verdict, report) = run_command_with_result(&VerifyCommand, &arguments);
  let report: Value = report.expect("Expect a report");
  let findings: Vec<Value> = report["checks"][0]["findings"].as_array().cloned().unwrap_or_default();
  let has_failure: bool = findings.iter().any(|it| it["severity"] == "failure");
  let read = |finding: &Value, name: &str| String::from(finding[name].as_str().unwrap_or_default());

  assert_eq!(verdict.is_err(), has_failure, "{report}");

  let mut found: Vec<Found> = findings
    .iter()
    .map(|it| Found {
      rule: read(it, "ruleId"),
      subject: read(it, "subject"),
      message: read(it, "message"),
    })
    .collect();

  found.sort_by(|first, second| first.rule.cmp(&second.rule));
  found
}

fn list_rules(found: &[Found]) -> Vec<&str> {
  found.iter().map(|it| it.rule.as_str()).collect()
}

/// Makes a tree, changes the document of its model, and checks the tree.
fn verify_model(name: &str, change: impl FnOnce(&mut Value)) -> XrfResult<Vec<Found>> {
  let tree: ModelTreeFixture = ModelTreeFixture::create(&format!("model-verify/{name}"))?;

  tree.edit(ModelTreeFixture::MODEL, |document, _| change(document))?;

  let found: Vec<Found> = verify(&tree, "");

  assert!(
    found.iter().all(|it| it.subject == ModelTreeFixture::MODEL),
    "{found:?}"
  );

  Ok(found)
}

#[test]
fn finds_nothing_in_what_the_import_writes() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/clean")?;

  for path in ["", "models", ModelTreeFixture::MODEL, ModelTreeFixture::CLIPS] {
    assert_eq!(verify(&tree, path), [], "{path}");
    assert_eq!(verify_over(&tree, path, &[&tree]), [], "{path}");
  }

  Ok(())
}

#[test]
fn finds_materials_that_name_no_texture() -> XrfResult {
  let rename = |name: &'static str| move |document: &mut Value| document["materials"][0]["name"] = json!(name);

  assert_eq!(
    list_rules(&verify_model("material", rename("Material.001"))?),
    ["model.refused"]
  );
  assert_eq!(
    list_rules(&verify_model("texture", rename("wpn\\other\\models.model"))?),
    ["model.missing-texture"]
  );
  assert_eq!(verify_model("copy", rename("wpn\\gun\\models.model.001"))?, []);

  Ok(())
}

#[test]
fn finds_hit_shapes_that_an_edit_broke() -> XrfResult {
  let change = |field: &'static str, value: Value| {
    move |document: &mut Value| ModelTreeFixture::find_node(document, "hit_sphere_")[field] = value
  };
  let stretched: Vec<Found> = verify_model("stretched", change("scale", json!([1.0, 2.0, 1.0])))?;

  assert_eq!(list_rules(&stretched), ["model.refused"]);
  assert!(stretched[0].message.contains("no sphere any more"), "{stretched:?}");
  assert_eq!(verify_model("grown", change("scale", json!([2.0, 2.0, 2.0])))?, []);
  assert_eq!(
    list_rules(&verify_model("unknown", change("name", json!("hit_ball")))?),
    ["model.refused"]
  );
  assert_eq!(
    list_rules(&verify_model("renamed", change("name", json!("Sphere")))?),
    ["model.refused"]
  );

  Ok(())
}

#[test]
fn accepts_a_bone_named_as_a_hit_shape() -> XrfResult {
  let found: Vec<Found> = verify_model("marker", |document| {
    let place: usize = document["nodes"].as_array().map_or(0, Vec::len);
    let bone: Value = document["skins"][0]["joints"][0].clone();
    let bone: &mut Value = &mut document["nodes"][bone.as_u64().unwrap_or_default() as usize];

    match bone["children"].as_array_mut() {
      Some(children) => children.push(json!(place)),
      None => bone["children"] = json!([place]),
    }

    document["nodes"]
      .as_array_mut()
      .expect("Expect nodes")
      .push(json!({ "name": "hit_marker" }));

    let skin: &mut Value = &mut document["skins"][0];

    skin["joints"].as_array_mut().expect("Expect joints").push(json!(place));

    if let Some(skin) = skin.as_object_mut() {
      skin.remove("inverseBindMatrices");
    }
  })?;

  assert!(found.iter().all(|it| !it.message.contains("hit_marker")), "{found:?}");

  Ok(())
}

#[test]
fn finds_a_bone_that_was_renamed_and_a_second_skeleton() -> XrfResult {
  let renamed: Vec<Found> = verify_model("bone", |document| {
    ModelTreeFixture::find_node(document, "bip01_bone_01")["name"] = json!("arm");
  })?;
  let doubled: Vec<Found> = verify_model("skeletons", |document| {
    let place: usize = document["nodes"].as_array().map_or(0, Vec::len);

    // Another model that was open in the same scene.
    document["scenes"][0]["nodes"]
      .as_array_mut()
      .expect("Expect a scene")
      .push(json!(place));
    document["nodes"]
      .as_array_mut()
      .expect("Expect nodes")
      .push(json!({ "name": "other" }));
    document["skins"]
      .as_array_mut()
      .expect("Expect skins")
      .push(json!({ "joints": [place] }));
  })?;

  assert_eq!(list_rules(&renamed), ["model.missing-bone"]);
  assert!(renamed[0].message.contains("bip01_bone_01"), "{renamed:?}");
  assert_eq!(list_rules(&doubled), ["model.refused"]);
  assert!(doubled[0].message.contains("2 skeletons"), "{doubled:?}");

  Ok(())
}

#[test]
fn finds_clips_whose_keys_are_between_the_frames_and_tells_the_rate_they_fit() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/rate")?;

  // The keys stay at 30 a second, and the set now asks for another rate.
  tree.edit_text(ModelTreeFixture::CLIPS_TEXT, "rate = 30", "rate = 24")?;

  let found: Vec<Found> = verify(&tree, "");

  assert_eq!(list_rules(&found), ["model.clip-rate"]);
  assert!(found[0].message.contains("2 clip(s) are not on 24"), "{found:?}");
  assert!(found[0].message.contains("They fit 30"), "{found:?}");

  Ok(())
}

#[test]
fn judges_each_clip_by_the_set_with_the_longest_prefix() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/prefixes")?;
  let set: &str = "[clip_set.legs]\nsource = \"models/walk_animation.glb\"\nprefix = walk_walk_1\nrate = 24\n\n";

  tree.edit_text(
    ModelTreeFixture::CLIPS_TEXT,
    "[clip_set.walk_animation]",
    &format!("{set}[clip_set.walk_animation]"),
  )?;

  let found: Vec<Found> = verify(&tree, ModelTreeFixture::CLIPS);
  let rates: Vec<&Found> = found.iter().filter(|it| it.rule == "model.clip-rate").collect();

  // The keys of both are at 30 a second, which the other set asks for.
  assert_eq!(rates.len(), 1, "{found:?}");
  assert!(
    rates[0].message.contains("1 clip(s) are not on 24") && rates[0].message.contains("walk_walk_1"),
    "{found:?}"
  );

  Ok(())
}

#[test]
fn reports_the_faults_of_the_input_and_not_those_of_a_root() -> XrfResult {
  let game: ModelTreeFixture = ModelTreeFixture::create("model-verify/game")?;
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/patch")?;

  // The mod has a texture and a patch alone, and the game a fault of its own.
  for text in [
    ModelTreeFixture::MODEL_TEXT,
    ModelTreeFixture::RIG_TEXT,
    ModelTreeFixture::CLIPS_TEXT,
  ] {
    xrf_fs::remove_file(tree.root.join(text))?;
  }

  game.edit_text(
    ModelTreeFixture::MODEL_TEXT,
    "[walk_animation]",
    "[walk_animation, swim]",
  )?;
  assert_eq!(verify_over(&tree, "", &[&game]), []);

  let game_through_mod: ModelTreeFixture = ModelTreeFixture {
    root: tree.root.join("../../game/models"),
  };

  assert_eq!(verify_over(&tree, "", &[&game_through_mod]), []);

  xrf_fs::write(
    tree.root.join("definitions/models/patch.ltx"),
    "![model.walker]\nsource = \"models/gone.glb\"\n",
  )?;

  let found: Vec<Found> = verify_over(&tree, "", &[&game]);

  assert_eq!(list_rules(&found), ["model.missing-source", "model.undescribed"]);
  assert_eq!(found[0].subject, "definitions/models/patch.ltx:2");

  Ok(())
}

#[test]
fn finds_a_mask_that_a_rig_of_a_mod_lacks() -> XrfResult {
  let game: ModelTreeFixture = ModelTreeFixture::create("model-verify/masked-game")?;
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/masked-mod")?;

  xrf_fs::remove_file(tree.root.join(ModelTreeFixture::CLIPS_TEXT))?;
  xrf_fs::remove_file(game.root.join(ModelTreeFixture::MODEL_TEXT))?;
  xrf_fs::remove_file(game.root.join(ModelTreeFixture::RIG_TEXT))?;
  tree.edit_text(ModelTreeFixture::RIG_TEXT, "legs =", "arms =")?;

  assert_eq!(list_rules(&verify_over(&tree, "", &[&game])), ["model.missing-mask"]);

  Ok(())
}

#[test]
fn finds_a_mask_that_a_model_without_a_rig_would_move() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/masked-without-rig")?;

  tree.edit_text(ModelTreeFixture::MODEL_TEXT, "rig = ", "; rig = ")?;

  let found: Vec<Found> = verify(&tree, "");

  assert_eq!(list_rules(&found), ["model.missing-mask"]);
  assert!(
    found[0].message.contains("walker plays it and names no rig"),
    "{found:?}"
  );

  Ok(())
}

#[test]
fn finds_a_bone_with_a_hit_shape_that_the_rig_does_not_list() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/unlisted")?;

  // Another case is the same name.
  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    ModelTreeFixture::find_node(document, "bip01_bone_02")["name"] = json!("Bip01_Bone_02");
  })?;
  assert_eq!(verify(&tree, ""), []);

  tree.edit_text(ModelTreeFixture::RIG_TEXT, ", bip01_bone_02]", "]")?;
  tree.edit_text(
    ModelTreeFixture::RIG_TEXT,
    "bip01_bone_02 = { surface = default, mass = 0 }\nbip01_bone_02.joint.kind = free\n",
    "",
  )?;

  let found: Vec<Found> = verify(&tree, "");

  assert_eq!(list_rules(&found), ["model.unlisted-bone"]);
  assert!(found[0].message.contains("the bones Bip01_Bone_02,"), "{found:?}");

  Ok(())
}

#[test]
fn finds_what_the_lines_of_a_rig_say_against_each_other() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/rig")?;

  tree.edit_text(
    ModelTreeFixture::RIG_TEXT,
    "legs = [",
    "arms = [Bip01_Bone_01]\nlegs = [",
  )?;
  tree.edit_text(
    ModelTreeFixture::RIG_TEXT,
    ".bones]\n",
    ".bones]\nbip01_bone_01.joint.angular_limit_y = [40, -10]\n",
  )?;

  // Another case is the same bone, for a mask that is alone too.

  let found: Vec<Found> = verify(&tree, "");

  assert_eq!(list_rules(&found), ["model.joint-limit", "model.shared-bone"]);
  assert!(
    found[0].message.contains("bip01_bone_01.joint.angular_limit_y"),
    "{found:?}"
  );
  assert!(
    found[1]
      .message
      .contains("masks.torso: the mask arms has the bones bip01_bone_01 too"),
    "{found:?}"
  );
  assert!(
    found
      .iter()
      .all(|it| it.subject.starts_with(ModelTreeFixture::RIG_TEXT)),
    "{found:?}"
  );

  Ok(())
}

#[test]
fn leaves_a_limit_that_is_no_number_to_the_schema() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/rig-number")?;

  tree.edit_text(
    ModelTreeFixture::RIG_TEXT,
    ".bones]\n",
    ".bones]\nbip01_bone_01.joint.angular_limit_y = [0, nan]\n",
  )?;

  let found: Vec<Found> = verify(&tree, "");

  assert_eq!(found.len(), 1, "{found:?}");
  assert_ne!(list_rules(&found), ["model.joint-limit"]);

  Ok(())
}

#[test]
fn finds_a_bone_that_a_mod_puts_into_a_second_mask() -> XrfResult {
  let game: ModelTreeFixture = ModelTreeFixture::create("model-verify/shared-game")?;
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/shared-mod")?;

  xrf_fs::remove_file(tree.root.join(ModelTreeFixture::MODEL_TEXT))?;
  xrf_fs::remove_file(tree.root.join(ModelTreeFixture::CLIPS_TEXT))?;

  // The game's masks come after it by name.
  let text: String = xrf_fs::read_to_string(tree.root.join(ModelTreeFixture::RIG_TEXT))?;
  let masks: &str = text
    .lines()
    .find(|it| it.ends_with(".masks]"))
    .expect("the rig has masks");

  xrf_fs::write(
    tree.root.join("definitions/models/patch.ltx"),
    format!("!{masks}\narms = [bip01_bone_01]\n"),
  )?;
  xrf_fs::remove_file(tree.root.join(ModelTreeFixture::RIG_TEXT))?;

  let found: Vec<Found> = verify_over(&tree, "", &[&game]);

  assert_eq!(list_rules(&found), ["model.shared-bone"]);
  assert_eq!(found[0].subject, "definitions/models/patch.ltx:2");
  assert!(
    found[0]
      .message
      .contains("masks.arms: the mask torso has the bones bip01_bone_01 too"),
    "{found:?}"
  );

  Ok(())
}

#[test]
fn finds_clips_and_bones_that_the_text_names_and_the_file_has_not() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/text")?;

  tree.edit_text(
    ModelTreeFixture::CLIPS_TEXT,
    "blend_out = 0.3333\n",
    "blend_out = 0.3333\n\n[clip_set.walk_animation.clips]\nrun.layer_bone = tail\nswim.layer_bone = BIP01_Bone_01\nswim.speed = 2\n",
  )?;
  tree.edit(ModelTreeFixture::CLIPS, |document, _| {
    document["animations"][0]["name"] = json!("run_0");
  })?;

  let found: Vec<Found> = verify(&tree, ModelTreeFixture::CLIPS);

  assert_eq!(
    list_rules(&found),
    ["model.foreign-clip", "model.missing-bone", "model.missing-clip"]
  );
  assert!(found[0].message.ends_with("run_0"), "{found:?}");
  assert!(found[1].message.contains("no bones tail"), "{found:?}");
  assert!(found[2].message.contains("no clips walk_run, walk_swim"), "{found:?}");

  Ok(())
}

#[test]
fn finds_names_that_lead_nowhere_between_definitions() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/names")?;

  tree.edit_text(ModelTreeFixture::MODEL_TEXT, "walker.glb", "gone.glb")?;
  tree.edit_text(
    ModelTreeFixture::MODEL_TEXT,
    "[walk_animation]",
    "[walk_animation, swim]",
  )?;
  tree.edit_text(ModelTreeFixture::RIG_TEXT, "[bip01_bone_01]", "[bip01_bone_01, tail]")?;

  let found: Vec<Found> = verify(&tree, "");

  assert_eq!(
    list_rules(&found),
    [
      "model.missing-bone",
      "model.missing-clip-set",
      "model.missing-source",
      "model.undescribed"
    ]
  );
  assert!(found[1].message.ends_with("nothing declares swim"), "{found:?}");
  assert!(
    found[2].subject.starts_with("definitions/models/walker.ltx:"),
    "{found:?}"
  );
  assert_eq!(found[3].subject, ModelTreeFixture::MODEL);

  // The clips are fine, and what is wrong elsewhere is not theirs.
  assert_eq!(verify(&tree, ModelTreeFixture::CLIPS), []);

  // The rig of a model that plays the set has no such mask, whichever of them is checked.
  tree.edit_text(ModelTreeFixture::CLIPS_TEXT, "mask = legs", "mask = arms")?;
  assert_eq!(
    list_rules(&verify(&tree, ModelTreeFixture::CLIPS)),
    ["model.missing-mask"]
  );

  Ok(())
}

#[test]
fn finds_masks_of_each_clip_set_that_a_name_stands_for() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/set-groups")?;
  let list_masked = || -> Vec<String> {
    let mut found: Vec<Found> = verify(&tree, "");

    assert!(found.iter().all(|it| it.rule != "model.missing-clip-set"), "{found:?}");
    found.retain(|it| it.rule == "model.missing-mask");
    found
      .iter()
      .filter_map(|it| it.message.split(' ').next().map(String::from))
      .collect()
  };

  xrf_fs::write(
    tree.root.join("definitions/models/groups.ltx"),
    ["walk", "walk-a", "walk.run", "walker", "swim.fast", "swim.slow"]
      .map(|name| format!("[clip_set.{name}]\nsource = models\\walk_animation.glb\nmask = arms\n"))
      .join("\n"),
  )?;

  // The set of the name itself, and those that go on after a dot.
  tree.edit_text(ModelTreeFixture::MODEL_TEXT, "[walk_animation]", "[walk]")?;
  assert_eq!(list_masked(), ["[clip_set.walk]", "[clip_set.walk.run]"]);

  // No set has the name itself.
  tree.edit_text(ModelTreeFixture::MODEL_TEXT, "[walk]", "[swim]")?;
  assert_eq!(list_masked(), ["[clip_set.swim.fast]", "[clip_set.swim.slow]"]);

  Ok(())
}

#[test]
fn passes_over_a_rig_that_only_another_rig_names() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/rig-of-rig")?;

  tree.edit_text(
    ModelTreeFixture::RIG_TEXT,
    "[rig.walker.masks]",
    "[rig.walker]\nrig = other\n\n[rig.walker.masks]",
  )?;
  xrf_fs::write(
    tree.root.join("definitions/models/other.ltx"),
    "[rig.other.masks]\nlegs = [tail]\n\n[rig.other.bones]\nroot = { surface = default, mass = 0 }\n",
  )?;

  let list_bones = |path: &str| -> usize {
    verify(&tree, path)
      .iter()
      .filter(|it| it.rule == "model.missing-bone")
      .count()
  };

  assert_eq!(list_bones(""), 1);
  assert_eq!(list_bones(ModelTreeFixture::MODEL), 0);

  Ok(())
}

#[test]
fn reports_what_does_not_read_and_checks_the_rest() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/unread")?;

  xrf_fs::write(tree.root.join(ModelTreeFixture::MODEL), b"glTF, but no more")?;
  assert_eq!(list_rules(&verify(&tree, "")), ["model.unreadable"]);

  // What a file that does not read declares is not reported as missing.
  tree.edit_text(ModelTreeFixture::CLIPS_TEXT, "[clip_set.walk_animation]", "[clip_set.")?;
  assert!(
    list_rules(&verify(&tree, "")).contains(&"model.definition"),
    "expect the broken text"
  );

  Ok(())
}

#[test]
fn tells_a_copy_of_a_texture_from_a_picture_of_the_models_own() -> XrfResult {
  let texture: &str = "textures/wpn/gun.png";
  let encode =
    |colour: [u8; 4]| -> XrfResult<Vec<u8>> { Ok(PngFile::encode(&RgbaImage::from_pixel(4, 4, Rgba(colour)))?.bytes) };

  for (name, picture, has_texture, expected) in [
    (
      "copy",
      encode([200, 100, 50, 255])?,
      true,
      &["model.embedded-image"][..],
    ),
    ("painted", encode([200, 100, 90, 255])?, true, &[]),
    ("own", encode([200, 100, 90, 255])?, false, &[]),
    ("broken", b"no picture".to_vec(), true, &["model.unreadable-image"]),
  ] {
    let tree: ModelTreeFixture = ModelTreeFixture::create(&format!("model-verify/picture-{name}"))?;

    tree.embed(&picture)?;

    if !has_texture {
      xrf_fs::remove_file(tree.root.join(texture))?;
    }

    assert_eq!(list_rules(&verify(&tree, "")), expected, "{name}");
  }

  Ok(())
}

#[test]
fn finds_a_picture_beside_a_model_where_the_game_does() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/beside")?;
  let game: ModelTreeFixture = ModelTreeFixture::create("model-verify/beside-game")?;
  let picture: PathBuf = game.root.join("models/gun.png");
  let name_picture = |uri: &str| -> XrfResult {
    tree.edit(ModelTreeFixture::MODEL, |document, _| {
      document["images"] = json!([{ "uri": uri }]);
      document["textures"] = json!([{ "source": 0 }]);
      document["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({ "index": 0 });
    })
  };
  let list = || {
    Vec::from_iter(
      verify_over(&tree, "models/walker.glb", &[&game])
        .into_iter()
        .map(|it| it.rule),
    )
  };

  for path in [&tree, &game].map(|it| it.root.join("textures/wpn/gun.png")) {
    xrf_fs::remove_file(path)?;
  }

  name_picture("Gun.png")?;
  assert_eq!(list(), ["model.missing-texture"]);

  ModelTreeFixture::write_picture(&picture, [0; 4])?;
  assert_eq!(list(), [""; 0]);

  name_picture("https://host/gun.png")?;
  assert_eq!(list(), ["model.missing-texture", "model.unused-image"]);

  name_picture("gun.png")?;
  xrf_fs::write(&picture, b"no picture")?;
  assert_eq!(list(), ["model.unreadable-image"]);

  Ok(())
}

#[test]
fn finds_a_texture_that_is_moved_on_its_uv_map_be_it_a_picture_or_a_reference() -> XrfResult {
  for (name, uri, moved, expected) in [
    (
      "picture",
      "gun.png",
      "baseColorTexture",
      &["model.texture-transform"][..],
    ),
    (
      "reference",
      "../textures/wpn/gun.png",
      "baseColorTexture",
      &["model.texture-transform"],
    ),
    ("other", "gun.png", "metallicRoughnessTexture", &[]),
  ] {
    let tree: ModelTreeFixture = ModelTreeFixture::create(&format!("model-verify/moved-{name}"))?;

    ModelTreeFixture::write_picture(&tree.root.join("models/gun.png"), [0; 4])?;
    tree.edit(ModelTreeFixture::MODEL, |document, _| {
      let texture: &mut Value = &mut document["materials"][0]["pbrMetallicRoughness"];

      texture["baseColorTexture"] = json!({ "index": 0 });
      texture[moved] = json!({ "index": 0, "extensions": { "KHR_texture_transform": { "scale": [2, 2] } } });
      document["images"] = json!([{ "uri": uri }]);
      document["textures"] = json!([{ "source": 0 }]);
      document["extensionsUsed"] = json!(["KHR_texture_transform"]);
    })?;

    assert_eq!(list_rules(&verify(&tree, "")), expected, "{name}");
  }

  Ok(())
}

#[test]
fn checks_a_text_with_its_arrays_and_the_pictures_beside_it() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/split")?;
  let path: PathBuf = tree.split_model(|_| {})?;

  assert!(verify(&tree, "").is_empty());

  let text: String = xrf_fs::read_to_string(&path)?;

  xrf_fs::write(&path, text.replacen('{', "{\"images\":[{\"uri\":\"gun.png\"}],", 1))?;
  ModelTreeFixture::write_picture(&path.with_file_name("gun.png"), [0; 4])?;

  assert_eq!(list_rules(&verify(&tree, "")), ["model.unused-image"]);

  xrf_fs::remove_file(path.with_extension("bin"))?;

  assert_eq!(list_rules(&verify(&tree, "models/walker.gltf")), ["model.unreadable"]);

  Ok(())
}

const VARIANT_TEXT: &str = "definitions/models/people/guard.ltx";

/// Writes a second model over the file of the first, which draws `to` in place of `from`.
fn write_variant(tree: &ModelTreeFixture, from: &str, to: &str) -> XrfResult {
  let text: String = format!(
    "[model.guard]\nsource = {}\nmaterial_remaps.1 = {{ from = {from}, to = {to} }}\nrig = walker\n",
    ModelTreeFixture::MODEL.replace('/', "\\")
  );

  xrf_fs::create_dir_all(tree.root.join("definitions/models/people"))?;
  xrf_fs::write(tree.root.join(VARIANT_TEXT), text)?;

  Ok(())
}

#[test]
fn finds_materials_that_a_variant_cannot_replace_or_draw() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/variant")?;
  let own: &str = "wpn\\gun\\models.model";

  write_variant(&tree, own, own)?;

  assert_eq!(verify(&tree, ""), []);

  // The name of a shader may end as a number that Blender adds.
  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    document["materials"][0]["name"] = json!("wpn\\gun\\models.100");
  })?;
  write_variant(&tree, "wpn\\gun\\models.100", own)?;

  assert_eq!(verify(&tree, ""), []);

  write_variant(&tree, own, own)?;

  // Blender numbers a name it has twice.
  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    document["materials"][0]["name"] = json!(format!("{own}.001"));
  })?;

  assert_eq!(verify(&tree, ""), []);

  write_variant(&tree, "wpn\\lost\\models.model", "wpn\\lost\\models.model")?;

  let found: Vec<Found> = verify(&tree, VARIANT_TEXT);

  assert_eq!(list_rules(&found), ["model.missing-material", "model.missing-texture"]);
  assert!(
    found
      .iter()
      .all(|it| it.subject.starts_with(&format!("{VARIANT_TEXT}:3"))),
    "{found:?}"
  );
  // An edit of the shared file may break its variants, wherever their definitions are.
  assert_eq!(verify(&tree, ModelTreeFixture::MODEL), found);
  assert_eq!(verify(&tree, "models"), found);

  write_variant(&tree, own, "gun")?;

  assert_eq!(list_rules(&verify(&tree, "")), ["model.unknown-material"]);

  Ok(())
}

#[test]
fn finds_a_variant_that_the_game_does_not_look_for_or_cannot_draw_from() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/variant-place")?;
  let text: &str = "[model.guard]\nsource = textures\\wpn\\gun.png\n";

  xrf_fs::create_dir_all(tree.root.join("models"))?;
  xrf_fs::write(tree.root.join("models/guard.ltx"), text)?;

  let found: Vec<Found> = verify(&tree, "models/guard.ltx");

  assert_eq!(list_rules(&found), ["model.missing-source", "model.unread-definition"]);
  assert!(found[0].message.contains("it is no glTF file"), "{found:?}");
  assert_eq!(found[1].subject, "models/guard.ltx");

  Ok(())
}

#[test]
fn reads_the_files_of_a_mod_as_the_game_does() -> XrfResult {
  let game: ModelTreeFixture = ModelTreeFixture::create("model-verify/layered-game")?;
  let own: ModelTreeFixture = ModelTreeFixture {
    root: game.root.with_file_name("mod"),
  };
  let patch: &str = "![model.walker]\nsource = models\\walk_animation.glb\n";
  let write = |file: &str, text: &str| -> XrfResult {
    xrf_fs::create_dir_all(own.root.join(file).parent().expect("a directory"))?;
    xrf_fs::write(own.root.join(file), text)?;

    Ok(())
  };

  // A mod may have a patch alone.
  write("definitions/models/patch.ltx", patch)?;
  assert_eq!(verify_over(&own, "", &[&game]), []);

  // A patch that the game does not read changes nothing.
  xrf_fs::remove_file(own.root.join("definitions/models/patch.ltx"))?;
  write("configs/patch.ltx", patch)?;

  let found: Vec<Found> = verify_over(&own, "", &[&game]);

  assert_eq!(list_rules(&found), ["model.unread-definition"]);
  assert_eq!(found[0].subject, "configs/patch.ltx");

  // One at the place of the game's file hides what it would patch.
  xrf_fs::remove_file(own.root.join("configs/patch.ltx"))?;
  write(ModelTreeFixture::MODEL_TEXT, patch)?;
  assert_eq!(list_rules(&verify_over(&own, "", &[&game])), ["model.definition"]);

  // The game's declaration counts already.
  xrf_fs::remove_file(own.root.join(ModelTreeFixture::MODEL_TEXT))?;
  write(
    "definitions/models/other.ltx",
    "[model.walker]\nsource = models\\walk_animation.glb\n",
  )?;

  let found: Vec<Found> = verify_over(&own, "", &[&game]);

  assert_eq!(list_rules(&found), ["model.definition"]);
  assert!(
    found[0].subject.starts_with("definitions/models/other.ltx"),
    "{found:?}"
  );

  Ok(())
}

#[test]
fn passes_over_the_partition_files_of_x_ray() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/partitions")?;

  xrf_fs::write(
    tree.root.join("models/arm.glb"),
    xrf_fs::read(tree.root.join(ModelTreeFixture::MODEL))?,
  )?;
  xrf_fs::create_dir_all(tree.root.join("meshes"))?;
  xrf_fs::write(
    tree.root.join("meshes/arm.ltx"),
    "[part_0]\nbip01 =\npartition_name = default\n",
  )?;

  assert_eq!(list_rules(&verify(&tree, "")), ["model.undescribed"]);

  Ok(())
}

#[test]
fn checks_a_mod_that_has_definitions_alone() -> XrfResult {
  let game: ModelTreeFixture = ModelTreeFixture::create("model-verify/variant-game")?;
  let own: ModelTreeFixture = ModelTreeFixture {
    root: game.root.with_file_name("mod"),
  };

  write_variant(&own, "wpn\\gun\\models.model", "wpn\\gun\\models.model")?;

  assert_eq!(verify_over(&own, "definitions", &[&game]), []);

  write_variant(&own, "wpn\\lost\\models.model", "wpn\\gun\\models.model")?;

  assert_eq!(
    list_rules(&verify_over(&own, VARIANT_TEXT, &[&game])),
    ["model.missing-material"]
  );

  Ok(())
}

#[test]
fn finds_what_keeps_the_definition_of_a_checked_file_from_the_game() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/refused-definition")?;
  let restore: String = xrf_fs::read_to_string(tree.root.join(ModelTreeFixture::MODEL_TEXT))?;
  let list = || -> Vec<Found> {
    let mut found: Vec<Found> = verify(&tree, ModelTreeFixture::MODEL);

    found.retain(|it| it.rule == "model.definition");
    found
  };

  // One that has no source is known by its name.
  tree.edit_text(ModelTreeFixture::MODEL_TEXT, "source =", "sources =")?;
  assert!(!list().is_empty());

  // A second of one name, which is in the file read first.
  xrf_fs::write(tree.root.join(ModelTreeFixture::MODEL_TEXT), &restore)?;
  xrf_fs::write(tree.root.join("definitions/models/other.ltx"), &restore)?;
  assert_eq!(list().len(), 1);
  xrf_fs::remove_file(tree.root.join("definitions/models/other.ltx"))?;
  assert_eq!(list(), []);

  // What does not parse may be the definition of any file.
  tree.edit_text(ModelTreeFixture::RIG_TEXT, "[rig.walker", "[rig.")?;
  assert_eq!(list().len(), 1);
  assert!(list()[0].subject.starts_with(ModelTreeFixture::RIG_TEXT));

  Ok(())
}

#[test]
fn passes_over_the_faults_of_another_model_in_one_file() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/joined")?;
  let text: String = xrf_fs::read_to_string(tree.root.join(ModelTreeFixture::MODEL_TEXT))?;

  xrf_fs::write(
    tree.root.join(ModelTreeFixture::MODEL_TEXT),
    format!("{text}\n[model.other]\nsource = models\\gone.glb\nspeed = 2\n"),
  )?;

  assert_eq!(verify(&tree, ModelTreeFixture::MODEL), []);
  assert_eq!(
    list_rules(&verify(&tree, ModelTreeFixture::MODEL_TEXT)),
    ["model.definition", "model.missing-source"]
  );

  Ok(())
}

#[test]
fn checks_a_model_of_a_level_with_the_others() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/level")?;
  let place: &str = "levels/zaton/meshes/door.glb";
  let text: &str = "[model.levels.zaton.meshes.door]\nsource = levels\\zaton\\meshes\\door.glb\nrig = walker\n";

  xrf_fs::create_dir_all(tree.root.join("levels/zaton/meshes"))?;
  xrf_fs::copy(tree.root.join(ModelTreeFixture::MODEL), tree.root.join(place))?;
  xrf_fs::write(tree.root.join("definitions/models/door.ltx"), text)?;
  // The copy names its pictures by paths from where the model was.
  tree.edit(place, |document, _| {
    document["images"] = json!([]);
    document["textures"] = json!([]);
    document["materials"][0]
      .as_object_mut()
      .map(|it| it.remove("pbrMetallicRoughness"));
  })?;

  for path in ["", "levels", place, ModelTreeFixture::MODEL] {
    assert_eq!(verify(&tree, path), [], "{path}");
  }

  Ok(())
}

#[test]
fn takes_the_root_of_a_model_from_its_own_tree() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/definitions/models/project")?;

  assert_eq!(verify(&tree, ""), []);
  assert_eq!(verify(&tree, ModelTreeFixture::MODEL), []);
  assert_eq!(verify(&tree, "models/weapons/../walker.glb"), []);

  // A directory of models may have one of that name below it.
  let nested: &str = "models/props/models/walker.glb";

  xrf_fs::create_dir_all(tree.root.join("models/props/models"))?;
  xrf_fs::rename(tree.root.join(ModelTreeFixture::MODEL), tree.root.join(nested))?;
  tree.edit_text(
    ModelTreeFixture::MODEL_TEXT,
    "models\\walker.glb",
    "models\\props\\models\\walker.glb",
  )?;

  assert_eq!(verify(&tree, nested), []);

  Ok(())
}

#[test]
fn tells_a_file_of_a_root_from_one_of_the_input_when_the_root_is_given_from_the_working_directory() -> XrfResult {
  let game: ModelTreeFixture = ModelTreeFixture::create("model-verify/relative-game")?;
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-verify/relative-mod")?;
  let list_names = |path: &Path| -> Vec<PathBuf> {
    path
      .components()
      .filter(|it| matches!(it, Component::Normal(_)))
      .map(|it| PathBuf::from(it.as_os_str()))
      .collect()
  };
  let root: PathBuf = list_names(&std::env::current_dir()?)
    .iter()
    .map(|_| PathBuf::from(".."))
    .chain(list_names(&game.root))
    .collect();
  let relative: ModelTreeFixture = ModelTreeFixture { root };

  xrf_fs::write(game.root.join("definitions/models/broken.ltx"), "[model.broken\n")?;

  let found: Vec<Found> = verify_over(&tree, "", &[&relative]);

  assert!(relative.root.is_relative());
  assert_eq!(list_rules(&found), ["model.unchecked-names"]);
  assert!(found[0].message.contains("broken.ltx"), "{found:?}");

  Ok(())
}
