use serde_json::{Value, json};
use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command_for_result;
use xrf_error::XrfResult;
use xrf_gltf::GltfFile;
use xrf_math::glam::{DAffine3, DVec3};

use crate::info::InfoCommand;
use crate::info::model_node_report::ModelNodeReport;
use crate::info::number_text::NumberText;
use crate::info::report::ModelInfoReport;
use crate::model_tree_fixture::ModelTreeFixture;

/// Returns the lines that describe a file of the tree.
fn describe(tree: &ModelTreeFixture, file: &str) -> XrfResult<Vec<String>> {
  let bytes: Vec<u8> = xrf_fs::read(tree.root.join(file))?;
  let file: GltfFile = GltfFile::read(&bytes, |_| panic!("Expect one file"))?;

  Ok(ModelInfoReport::read(&file)?.format_lines())
}

/// Returns the lines of `after` that differ from those of `before`.
fn list_changes<'a>(before: &[String], after: &'a [String]) -> Vec<&'a str> {
  assert_eq!(before.len(), after.len());

  before
    .iter()
    .zip(after)
    .filter(|(old, new)| old != new)
    .map(|(_, new)| new.as_str())
    .collect()
}

#[test]
fn describes_a_model() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/model")?;

  assert_eq!(
    describe(&tree, ModelTreeFixture::MODEL)?.join("\n"),
    "\
Written by
  xrf-model-xray-import
Parts: 1
  wpn\\gun\\models.model on walker_mesh
    3 vertices, 2 triangles
    surface 1.0000 m2, on the texture 1.000
    from -1.000 0.000 1.000 to 0.000 1.000 1.000
Materials: 2
  hit_shape: no picture
  wpn\\gun\\models.model: no picture
Bones: 3
  bip01_bone_00: at -0.100 0.200 0.300, turned 20.9 degrees about 0.35 -0.50 -0.79
    bip01_bone_01: at -0.100 0.200 0.300, turned 40.7 degrees about 0.44 -0.46 -0.77
    bip01_bone_02: at -0.100 0.200 0.300, turned 59.1 degrees about 0.52 -0.41 -0.75
Hit shapes: 1
  hit_sphere_bip01_bone_02: on bone bip01_bone_02, surface 2.9653 m2, from -1.016 0.325 0.822 to -0.019 1.292 1.796
Other nodes: 1
  walker_model: at 0.000 0.000 0.000"
  );

  Ok(())
}

#[test]
fn describes_clips_in_the_order_of_their_names() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/clips")?;
  let lines: Vec<String> = describe(&tree, ModelTreeFixture::CLIPS)?;

  assert_eq!(
    lines[lines.len() - 3..],
    [
      "Clips: 2",
      "  walk_walk_0: 0.133 s, 3 nodes, turning 138 degrees and moving 0.57 m",
      "  walk_walk_1: 0.133 s, 3 nodes, turning 138 degrees and moving 0.57 m",
    ]
  );

  tree.edit(ModelTreeFixture::CLIPS, |document, _| {
    document["animations"].as_array_mut().expect("Expect clips").reverse();
  })?;
  assert_eq!(describe(&tree, ModelTreeFixture::CLIPS)?, lines);

  Ok(())
}

#[test]
fn shows_a_vertex_that_moved_and_a_picture_that_came_in() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/edits")?;
  let lines: Vec<String> = describe(&tree, ModelTreeFixture::MODEL)?;

  tree.edit(ModelTreeFixture::MODEL, |document, buffer| {
    let array: usize = document["meshes"]
      .as_array()
      .into_iter()
      .flatten()
      .find(|it| it["name"] == "walker")
      .and_then(|it| it["primitives"][0]["attributes"]["POSITION"].as_u64())
      .expect("Expect the places of the vertices") as usize;
    let array: &Value = &document["accessors"][array];
    let view: &Value = &document["bufferViews"][array["bufferView"].as_u64().expect("Expect a view") as usize];
    let start: usize = [array, view]
      .iter()
      .filter_map(|it| it["byteOffset"].as_u64())
      .sum::<u64>() as usize;

    buffer[start..start + 4].copy_from_slice(&(-5.0_f32).to_le_bytes());
  })?;

  let moved: Vec<String> = describe(&tree, ModelTreeFixture::MODEL)?;
  let changes: Vec<&str> = list_changes(&lines, &moved);

  assert_eq!(changes.len(), 2, "{changes:?}");
  assert!(changes[0].starts_with("    surface "), "{changes:?}");
  assert!(changes[1].starts_with("    from -5.000 "), "{changes:?}");

  tree.embed(&[7; 40])?;

  let first: Vec<String> = describe(&tree, ModelTreeFixture::MODEL)?;

  assert_eq!(list_changes(&moved, &first).len(), 1, "one material has the picture");

  tree.embed(&[8; 40])?;

  let second: Vec<String> = describe(&tree, ModelTreeFixture::MODEL)?;

  assert_eq!(
    list_changes(&first, &second).len(),
    1,
    "another picture of the same size"
  );

  Ok(())
}

#[test]
fn lists_alike_what_an_editor_reordered() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/order")?;

  // Two bones of one name, of which one has a node on it, and two nodes of one name.
  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    ModelTreeFixture::find_node(document, "bip01_bone_02")["name"] = json!("bip01_bone_01");

    let nodes: &mut Vec<Value> = document["nodes"].as_array_mut().expect("Expect nodes");
    let socket: usize = nodes.len();

    nodes.push(json!({ "name": "socket", "translation": [1, 0, 0] }));
    nodes.push(json!({ "name": "socket", "translation": [2, 0, 0] }));
    ModelTreeFixture::find_node(document, "bip01_bone_00")["children"]
      .as_array_mut()
      .expect("Expect bones")
      .extend([json!(socket), json!(socket + 1)]);
  })?;

  let lines: Vec<String> = describe(&tree, ModelTreeFixture::MODEL)?;

  assert!(
    lines.contains(&String::from("  socket: on bone bip01_bone_00, at 2.000 0.000 0.000")),
    "{lines:?}"
  );

  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    for node in document["nodes"].as_array_mut().into_iter().flatten() {
      if let Some(children) = node["children"].as_array_mut() {
        children.reverse();
      }
    }

    let materials: &mut Vec<Value> = document["materials"].as_array_mut().expect("Expect materials");
    let last: u64 = materials.len() as u64 - 1;

    materials.reverse();

    for mesh in document["meshes"].as_array_mut().into_iter().flatten() {
      for part in mesh["primitives"].as_array_mut().into_iter().flatten() {
        part["material"] = json!(last - part["material"].as_u64().expect("Expect a material"));
      }
    }
  })?;
  assert_eq!(describe(&tree, ModelTreeFixture::MODEL)?, lines);

  Ok(())
}

#[test]
fn shows_a_hit_shape_that_another_bone_has_now() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/hit-shape")?;

  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    let children: Value = ModelTreeFixture::find_node(document, "bip01_bone_02")["children"].take();

    ModelTreeFixture::find_node(document, "bip01_bone_02")
      .as_object_mut()
      .expect("Expect a node")
      .remove("children");
    ModelTreeFixture::find_node(document, "bip01_bone_01")["children"] = children;
  })?;

  let lines: Vec<String> = describe(&tree, ModelTreeFixture::MODEL)?;

  assert!(
    lines
      .iter()
      .any(|it| it.starts_with("  hit_sphere_bip01_bone_02: on bone bip01_bone_01, ")),
    "{lines:?}"
  );

  Ok(())
}

#[test]
fn describes_strips_and_keeps_names_on_their_lines() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/odd")?;

  tree.edit(ModelTreeFixture::MODEL, |document, _| {
    for mesh in document["meshes"].as_array_mut().into_iter().flatten() {
      mesh["primitives"][0]["mode"] = json!(5);
    }

    document["materials"][0]["name"] = json!("wpn\\gun\nParts: 9");
  })?;

  let lines: Vec<String> = describe(&tree, ModelTreeFixture::MODEL)?;

  assert!(
    lines.contains(&String::from("  wpn\\gun\\nParts: 9: no picture")),
    "{lines:?}"
  );
  // Six corners are two triangles of a list, and four of a strip.
  assert!(
    lines.contains(&String::from("    3 vertices, 4 triangles")),
    "{lines:?}"
  );

  Ok(())
}

/// Runs the command on a file of the tree and returns its report.
fn run(tree: &ModelTreeFixture, file: &str) -> CommandResult<Option<Value>> {
  run_command_for_result(
    &InfoCommand,
    &[
      String::from("info"),
      tree.root.join(file).display().to_string(),
      String::from("--json"),
    ],
  )
}

#[test]
fn reports_the_keys_of_clips_and_the_depth_of_bones() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/report")?;
  let report: Value = run(&tree, ModelTreeFixture::CLIPS)
    .expect("Expect a model")
    .expect("Expect a report");

  assert_eq!(report["clips"][0]["keys"], 18);
  assert_eq!(report["bones"][1]["depth"], 1);
  assert_eq!(report["bones"][1]["bone"], "bip01_bone_00");

  Ok(())
}

#[test]
fn reports_a_text_with_its_arrays_beside_it_as_the_binary_file() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/text")?;
  let binary: Option<Value> = run(&tree, ModelTreeFixture::MODEL).expect("Expect a model");

  tree.split_model(|_| ())?;
  assert_eq!(run(&tree, "models/walker.gltf").expect("Expect a model"), binary);

  Ok(())
}

#[test]
fn refuses_what_is_no_model() -> XrfResult {
  let tree: ModelTreeFixture = ModelTreeFixture::create("model-info/broken")?;

  xrf_fs::write(tree.root.join("models/broken.glb"), b"broken")?;
  assert!(run(&tree, "models/broken.glb").is_err());

  Ok(())
}

#[test]
fn writes_equal_numbers_and_turns_alike() {
  assert_eq!(NumberText::format(-0.0004, 3), "0.000");
  assert_eq!(NumberText::format(-0.0005001, 3), "-0.001");

  let describe = |place: DAffine3| ModelNodeReport::new("bone", None, 0, &place).format_bone();
  let turn = |axis: DVec3| describe(DAffine3::from_axis_angle(axis.normalize(), std::f64::consts::PI));

  assert_eq!(turn(DVec3::Y), turn(-DVec3::Y));
  // Neither side of where a small component rounds to nothing changes the direction.
  assert!(turn(DVec3::new(0.0049, -1.0, 0.0)).ends_with("about 0.00 1.00 0.00"));
  assert!(turn(DVec3::new(0.0051, -1.0, 0.0)).ends_with("about -0.01 1.00 0.00"));
  assert_eq!(
    turn(DVec3::Y),
    "  bone: at 0.000 0.000 0.000, turned 180.0 degrees about 0.00 1.00 0.00"
  );
  assert_eq!(
    describe(DAffine3::from_scale(DVec3::splat(100.0))),
    "  bone: at 0.000 0.000 0.000, scaled 100.000 100.000 100.000"
  );
  assert!(describe(DAffine3::from_scale(DVec3::new(-1.0, 1.0, 1.0))).ends_with("scaled -1.000 1.000 1.000"));
}
