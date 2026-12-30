use xrf_error::XrfResult;
use xrf_gltf::GltfBuilder;
use xrf_math::Vector3d;
use xrf_visual::{VisualBone, VisualTransform};

use crate::definition::model_bones::ModelBones;
use crate::model_skeleton::ModelSkeleton;

fn bone(name: &str, parent: &str) -> VisualBone {
  VisualBone {
    name: name.to_owned(),
    parent: parent.to_owned(),
    parent_index: None,
    bind_transform: Some(VisualTransform::of_spawn(&Vector3d::ZERO, &Vector3d::ZERO)),
  }
}

fn get_error(bones: &[VisualBone]) -> String {
  let result: XrfResult<ModelSkeleton> =
    ModelSkeleton::push_into(&mut GltfBuilder::new("test"), &ModelBones::new(bones), &[]);

  result.err().expect("expect the bones to be refused").to_string()
}

#[test]
fn refuses_two_bones_of_one_name_whatever_their_case() {
  assert!(get_error(&[bone("root", ""), bone("hand", ""), bone("Hand", "")]).contains("'Hand'"));
}

#[test]
fn refuses_a_bone_whose_parent_is_not_there() {
  assert!(get_error(&[bone("root", ""), bone("hand", "arm")]).contains("'arm'"));
}
