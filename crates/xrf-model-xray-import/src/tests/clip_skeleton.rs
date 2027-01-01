use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearchPlan};
use xrf_visual::VisualBone;

use crate::clip::clip_skeletons::ClipSkeletons;
use crate::fixtures::{BankFixture, PartFixture};

/// Reads the skeletons of a tree with the bank `meshes\walk.omf` and `models`, each with its place.
fn list(tree: &str, models: &[(&str, Vec<u8>)]) -> XrfResult<ClipSkeletons> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("clip-skeleton/{tree}"))?;

  xrf_fs::create_dir_all(root.join("meshes"))?;
  xrf_fs::write(root.join("meshes/walk.omf"), BankFixture::new(&["walk"]).render()?)?;

  for (name, model) in models {
    xrf_fs::write(root.join("meshes").join(name), model)?;
  }

  Ok(ClipSkeletons::read(
    &XraySearchPlan::new()
      .with_root_mode("tree", &root, XrayMountMode::Directory)?
      .open()?,
  ))
}

fn find<'a>(skeletons: &'a ClipSkeletons, bones: &[&str]) -> XrfResult<&'a str> {
  skeletons
    .find(&XrayLogicalPath::new("meshes\\walk.omf")?, bones)
    .map(|it| it.model.as_str())
}

#[test]
fn takes_the_skeleton_of_a_model_that_plays_the_bank_before_any_other() -> XrfResult {
  let parts: [PartFixture; 1] = [PartFixture::new("wpn\\gun", "models\\model")];
  let model: Vec<u8> = PartFixture::render_model(&parts)?;
  let skeletons: ClipSkeletons = list(
    "played",
    &[
      ("a.ogf", model.clone()),
      ("b.ogf", PartFixture::render_model_playing(&parts, &["walk"])?),
      ("broken.ogf", model[..model.len() - 1].to_vec()),
    ],
  )?;

  assert_eq!(skeletons.skeletons.len(), 2);
  assert_eq!(find(&skeletons, &["BIP01_bone_02", "bip01_bone_00"])?, "meshes\\b.ogf");

  let error: String = find(&skeletons, &["tail"])
    .expect_err("expect no model to have the bone")
    .to_string();

  assert!(
    error.contains("1 model(s) do not read, meshes\\broken.ogf among them: "),
    "{error}"
  );

  Ok(())
}

#[test]
fn takes_any_model_with_the_bones_when_none_plays_the_bank_and_refuses_without_one() -> XrfResult {
  let parts: [PartFixture; 1] = [PartFixture::new("wpn\\gun", "models\\model")];
  let mut skeletons: ClipSkeletons = list(
    "unplayed",
    &[
      ("b.ogf", PartFixture::render_model(&parts)?),
      ("a.ogf", PartFixture::render_model(&parts)?),
    ],
  )?;

  assert_eq!(find(&skeletons, &["bip01_bone_02"])?, "meshes\\a.ogf");

  // The smaller skeleton wins over the earlier name.
  let extra: VisualBone = skeletons.skeletons[0].bones[1].clone();

  skeletons.skeletons[0].bones.push(extra);

  assert_eq!(find(&skeletons, &["bip01_bone_02"])?, "meshes\\b.ogf");

  skeletons.skeletons[0].bones.pop();

  assert!(find(&skeletons, &["bip01_bone_02", "tail"]).is_err());

  // The third bone now hangs under the second in one of them.
  skeletons.skeletons[0].bones[2].parent = skeletons.skeletons[0].bones[1].name.clone();

  let error: String = find(&skeletons, &["bip01_bone_02"])
    .expect_err("expect the models to disagree")
    .to_string();

  assert!(
    error.contains("meshes\\a.ogf") && error.contains("meshes\\b.ogf"),
    "{error}"
  );

  Ok(())
}
