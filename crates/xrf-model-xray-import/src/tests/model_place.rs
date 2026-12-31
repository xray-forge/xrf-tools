use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_vfs::XrayLogicalPath;

use crate::model_place::ModelPlace;

#[test]
fn names_clips_after_their_bank_without_what_all_banks_end_with() -> XrfResult {
  let prefix = |path: &str| XrayLogicalPath::new(path).map(|it| ModelPlace::name_prefix(&it));

  assert_eq!(
    prefix("meshes\\wpn_hand\\wpn_hand_ak74_hud_animation.omf")?,
    "wpn_hand_ak74_"
  );
  assert_eq!(prefix("meshes\\actors\\stalker_animation.omf")?, "stalker_");
  assert_eq!(prefix("meshes\\door.ogf")?, "door_");
  assert_eq!(prefix("meshes\\_animation.omf")?, "_animation_");

  Ok(())
}

#[test]
fn places_a_part_of_a_bank_in_a_directory_of_the_banks_name() -> XrfResult {
  let bank: XrayLogicalPath = XrayLogicalPath::new("meshes\\actors\\stalker_animation.omf")?;

  assert_eq!(
    ModelPlace::name_group(&bank, Some("norm_torso"), GltfFormat::Binary)?.as_str(),
    "models\\actors\\stalker_animation\\norm_torso.glb"
  );
  assert_eq!(
    ModelPlace::name_gltf(&bank, GltfFormat::Text)?.as_str(),
    "models\\actors\\stalker_animation.gltf"
  );

  Ok(())
}

#[test]
fn leaves_a_model_beside_its_level() -> XrfResult {
  let model: XrayLogicalPath = XrayLogicalPath::new("levels\\zaton\\door.ogf")?;

  assert_eq!(
    ModelPlace::name_gltf(&model, GltfFormat::Binary)?.as_str(),
    "levels\\zaton\\door.glb"
  );

  Ok(())
}
