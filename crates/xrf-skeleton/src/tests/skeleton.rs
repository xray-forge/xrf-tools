//! Bones by name.

use xrf_math::Affine3d;

use crate::{Bone, Skeleton};

#[test]
fn finds_a_bone_whatever_its_case_and_the_first_of_a_name() {
  let skeleton: Skeleton = Skeleton {
    bones: vec![
      Bone::new("root", None, Affine3d::IDENTITY),
      Bone::new("Spine", Some(0), Affine3d::IDENTITY),
      Bone::new("spine", Some(1), Affine3d::IDENTITY),
    ],
  };

  assert_eq!(skeleton.find_bone("SPINE"), Some(1));
  assert_eq!(skeleton.find_bone("head"), None);
}
