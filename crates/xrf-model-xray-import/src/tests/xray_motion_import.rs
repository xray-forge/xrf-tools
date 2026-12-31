use std::path::PathBuf;

use serde_json::Value;
use xray_ogf::OgfFile;
use xray_skeleton::SkeletonMotionBank;
use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_math::glam::{DAffine3, Mat4, Quat, Vec3};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearch, XraySearchPlan};
use xrf_visual::{VisualMotionBaker, VisualMotionPose, VisualTransform};

use crate::fixtures::{BankFixture, PartFixture};
use crate::model_space::ModelSpace;
use crate::tests::document::{floats, index, read, read_floats};
use crate::{ImportedClips, ImportedModel, XrayModelImport, XrayMotionImport};

fn parts() -> [PartFixture; 1] {
  [PartFixture::new("wpn\\gun", "models\\model")]
}

/// Opens a tree with one model that plays `meshes\walk_animation.omf`.
fn open(tree: &str) -> XrfResult<XraySearch> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("motion-import/{tree}"))?;

  xrf_fs::create_dir_all(root.join("meshes"))?;
  xrf_fs::write(
    root.join("meshes/walker.ogf"),
    PartFixture::render_model_playing(&parts(), &["walk_animation"])?,
  )?;

  XraySearchPlan::new()
    .with_root_mode("tree", &root, XrayMountMode::Directory)?
    .open()
}

fn import(tree: &str, bank: &BankFixture) -> XrfResult<Vec<ImportedClips>> {
  XrayMotionImport::new(&open(tree)?, GltfFormat::Binary)
    .import(bank.render()?, &XrayLogicalPath::new("meshes\\walk_animation.omf")?)
}

fn list_clip_names(document: &Value) -> Vec<&str> {
  document["animations"]
    .as_array()
    .expect("expect clips")
    .iter()
    .filter_map(|it| it["name"].as_str())
    .collect()
}

/// Returns the transform of a node and everything above it at key `frame` of `clip`.
fn pose(document: &Value, buffer: &[u8], clip: &Value, node: usize, frame: usize) -> Mat4 {
  let mut rotation: [f32; 4] = floats(&document["nodes"][node]["rotation"]);
  let mut translation: [f32; 3] = floats(&document["nodes"][node]["translation"]);

  for channel in clip["channels"].as_array().expect("expect channels") {
    if index(&channel["target"]["node"]) != node {
      continue;
    }

    let sampler: &Value = &clip["samplers"][index(&channel["sampler"])];
    let times: Vec<f32> = read_floats(document, buffer, &sampler["input"]);
    let values: Vec<f32> = read_floats(document, buffer, &sampler["output"]);
    // A bone that is held has one key.
    let key: usize = frame.min(times.len() - 1);

    assert!((times[key] - key as f32 / 30.0).abs() < 1e-6);

    if channel["target"]["path"] == "rotation" {
      rotation = values.as_chunks::<4>().0[key];
    } else {
      translation = values.as_chunks::<3>().0[key];
    }
  }

  let local: Mat4 = Mat4::from_rotation_translation(Quat::from_array(rotation), Vec3::from_array(translation));
  let above: Option<usize> = document["nodes"]
    .as_array()
    .expect("expect nodes")
    .iter()
    .position(|it| {
      it["rotation"].is_array()
        && it["children"]
          .as_array()
          .is_some_and(|it| it.iter().any(|it| index(it) == node))
    });

  above.map_or(local, |it| pose(document, buffer, clip, it, frame) * local)
}

/// Checks every bone in every frame of the only clip against the renderer's own pose of the model.
fn assert_poses(glb: &[u8], bank: &BankFixture) -> XrfResult {
  let (document, buffer) = read(glb);
  let clip: &Value = &document["animations"][0];
  let bank: SkeletonMotionBank = bank.create();
  let model: OgfFile = OgfFile::read_from_bytes(PartFixture::render_model(&parts())?)?;
  let baked: VisualMotionPose = VisualMotionBaker::bake(
    &model.bones.expect("expect bones").bones,
    &model.ik_data.expect("expect binds").bones,
    &bank.parts,
    &bank.motions[0],
  )?;
  let joints: &Value = &document["skins"][0]["joints"];

  assert_eq!((baked.description.frame_count, baked.description.bone_count), (5, 3));

  for (place, floats) in baked
    .transforms
    .as_chunks::<{ VisualTransform::FLOATS }>()
    .0
    .iter()
    .enumerate()
  {
    let drawn: Mat4 = Mat4::from_cols_array(&VisualTransform::from_floats(floats).to_matrix());
    let expected: Mat4 = Mat4::from(ModelSpace::turn_transform(DAffine3::from_mat4(drawn.as_dmat4())).as_affine3());
    let written: Mat4 = pose(&document, buffer, clip, index(&joints[place % 3]), place / 3);

    assert!(
      written.abs_diff_eq(expected, 2e-4),
      "expect bone {} of frame {} at {expected}, got {written}",
      place % 3,
      place / 3
    );
  }

  Ok(())
}

#[test]
fn moves_bones_as_the_drawn_model_does_in_every_frame() -> XrfResult {
  let bank: BankFixture = BankFixture::new(&["walk_fwd"]);

  assert_poses(&import("poses", &bank)?[0].content.bytes, &bank)
}

#[test]
fn moves_bones_by_the_motions_a_model_holds() -> XrfResult {
  let bank: BankFixture = BankFixture::new(&["idle"]);
  let ogf: Vec<u8> = PartFixture::render_model_holding(&parts(), &bank.create())?;
  let model: ImportedModel = XrayModelImport::new(&open("own-poses")?, GltfFormat::Binary)
    .import(ogf, &XrayLogicalPath::new("meshes\\door.ogf")?)?;

  assert_poses(&model.content.bytes, &bank)
}

#[test]
fn keeps_the_length_of_a_clip_in_which_no_bone_moves() -> XrfResult {
  let files: Vec<ImportedClips> = import(
    "still",
    &BankFixture {
      frames: 90,
      is_still: true,
      ..BankFixture::new(&["cam"])
    },
  )?;
  let (document, buffer) = read(&files[0].content.bytes);
  let sampler: &Value = &document["animations"][0]["samplers"][0];
  let keys: Vec<f32> = read_floats(&document, buffer, &sampler["output"]);

  assert_eq!(read_floats(&document, buffer, &sampler["input"]), [0.0, 89.0 / 30.0]);
  assert_eq!(keys[..4], keys[4..]);

  Ok(())
}

#[test]
fn knows_its_own_unedited_files_of_a_bank() -> XrfResult {
  let glb: Vec<u8> = import("own-files", &BankFixture::new(&["walk"]))?
    .remove(0)
    .content
    .bytes;
  let is_written_from =
    |glb: &[u8], path: &str| XrayLogicalPath::new(path).map(|it| XrayMotionImport::is_written_from(glb, &it));

  assert!(is_written_from(&glb, "meshes\\walk_animation.omf")?);
  assert!(!is_written_from(&glb, "meshes\\run_animation.omf")?);
  assert!(!is_written_from(b"edited", "meshes\\walk_animation.omf")?);

  Ok(())
}

#[test]
fn turns_from_key_to_key_the_short_way() -> XrfResult {
  let files: Vec<ImportedClips> = import("short", &BankFixture::new(&["walk_fwd"]))?;
  let (document, buffer) = read(&files[0].content.bytes);
  let clip: &Value = &document["animations"][0];

  for sampler in clip["samplers"].as_array().expect("expect samplers") {
    if document["accessors"][index(&sampler["output"])]["type"] == "VEC4" {
      for pair in read_floats(&document, buffer, &sampler["output"])
        .as_chunks::<4>()
        .0
        .windows(2)
      {
        assert!(Quat::from_array(pair[0]).dot(Quat::from_array(pair[1])) > 0.9);
      }
    }
  }

  Ok(())
}

#[test]
fn never_times_a_key_before_its_frame() -> XrfResult {
  let files: Vec<ImportedClips> = import(
    "times",
    &BankFixture {
      frames: 200,
      ..BankFixture::new(&["walk_fwd"])
    },
  )?;
  let (document, buffer) = read(&files[0].content.bytes);
  let times: Vec<f32> = read_floats(&document, buffer, &document["animations"][0]["samplers"][0]["input"]);

  assert_eq!(times.len(), 200);

  for (frame, time) in times.iter().enumerate() {
    let written: f64 = f64::from(*time) * 30.0;

    assert!(
      written >= frame as f64 && written < frame as f64 + 1e-4,
      "expect frame {frame}, got {written}"
    );
  }

  Ok(())
}

#[test]
fn names_clips_after_the_bank_and_splits_a_large_one_into_files() -> XrfResult {
  let small: Vec<ImportedClips> = import("small", &BankFixture::new(&["walk_fwd", "run"]))?;
  let names: Vec<String> = (0..60)
    .flat_map(|it| [format!("walk_{it}"), format!("run_{it}")])
    .collect();
  let large: Vec<ImportedClips> = import(
    "large",
    &BankFixture::new(&names.iter().map(String::as_str).collect::<Vec<&str>>()),
  )?;

  assert_eq!(small.len(), 1);
  assert_eq!(small[0].path.as_str(), "models\\walk_animation.glb");
  assert_eq!(small[0].clip_set.clips.len(), 2);
  assert_eq!(
    list_clip_names(&read(&small[0].content.bytes).0),
    ["walk_walk_fwd", "walk_run"]
  );
  assert_eq!(
    large
      .iter()
      .map(|it| (it.path.as_str(), it.clip_set.clips.len()))
      .collect::<Vec<(&str, usize)>>(),
    [
      ("models\\walk_animation\\run.glb", 60),
      ("models\\walk_animation\\walk.glb", 60),
    ]
  );

  Ok(())
}

#[test]
fn leaves_out_a_translation_that_is_not_a_number_and_says_so() -> XrfResult {
  let files: Vec<ImportedClips> = import(
    "broken",
    &BankFixture {
      held: [0.0, f32::NAN, 0.0],
      ..BankFixture::new(&["walk_fwd"])
    },
  )?;
  let (document, _) = read(&files[0].content.bytes);
  let channels: &Vec<Value> = document["animations"][0]["channels"]
    .as_array()
    .expect("expect channels");

  assert_eq!(channels.len(), 5);
  assert_eq!(files[0].skipped_translations["walk_walk_fwd"], ["bip01_bone_01"]);

  Ok(())
}

#[test]
fn refuses_two_motions_of_one_name() -> XrfResult {
  let error: String = import("twice", &BankFixture::new(&["walk", "Walk"]))
    .expect_err("expect the bank to be refused")
    .to_string();

  assert!(error.contains("'Walk'"), "{error}");

  Ok(())
}

#[test]
fn keeps_the_motions_a_model_holds_in_the_file_of_the_model() -> XrfResult {
  let ogf: Vec<u8> = PartFixture::render_model_holding(&parts(), &BankFixture::new(&["idle", "open"]).create())?;
  let model: ImportedModel =
    XrayModelImport::new(&open("held")?, GltfFormat::Binary).import(ogf, &XrayLogicalPath::new("meshes\\door.ogf")?)?;

  assert_eq!(model.clip_set.map(|it| it.clips.len()), Some(2));
  assert_eq!(
    list_clip_names(&read(&model.content.bytes).0),
    ["door_idle", "door_open"]
  );

  Ok(())
}
