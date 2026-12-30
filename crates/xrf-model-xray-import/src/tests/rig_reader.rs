use xray_ogf::OgfBoneIkData;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_skeleton::{SkeletonBoneShape, SkeletonJointKind, SkeletonPart, SkeletonPartBone};
use xrf_math::Vector3d;
use xrf_model_definition::{RigBone, RigJoint, RigJointKind};
use xrf_visual::VisualBone;

use crate::definition::model_bones::ModelBones;
use crate::definition::rig_reader::RigReader;

fn create_bones() -> Vec<VisualBone> {
  [("Root", None), ("tail 1", Some(0)), ("jaw", Some(0))]
    .into_iter()
    .map(|(name, parent_index)| VisualBone {
      name: name.to_owned(),
      parent: String::new(),
      parent_index,
      bind_transform: None,
    })
    .collect()
}

fn create_binds() -> Vec<OgfBoneIkData> {
  let mut binds: Vec<OgfBoneIkData> = (0..3)
    .map(|_| OgfSkeletonFixture::render_bind(Vector3d::ZERO, Vector3d::ZERO))
    .collect();

  binds[1].game_material = String::from("Creatures\\Tail");
  binds[1].mass = 2.5;
  binds[1].center_of_mass = Vector3d::new(0.5, 0.25, -1.0);
  binds[1].shape.flags = SkeletonBoneShape::NO_PICKABLE_FLAG | SkeletonBoneShape::REMOVE_AFTER_BREAK_FLAG;
  binds[2].joint.kind = SkeletonJointKind::Unknown(9);
  binds[2].mass = 4e-34;

  binds
}

fn part(name: &str, bones: &[&str]) -> SkeletonPart {
  SkeletonPart {
    name: name.to_owned(),
    bones: (0..)
      .zip(bones)
      .map(|(run, name)| SkeletonPartBone {
        name: String::from(*name),
        run,
      })
      .collect(),
  }
}

#[test]
fn reads_each_bone_in_the_space_of_the_file_and_leaves_out_garbage() {
  let sources: Vec<VisualBone> = create_bones();
  let read: RigReader = RigReader::read(&ModelBones::new(&sources), &create_binds(), &[]);

  assert_eq!(read.rig.bones[0].joint, RigJoint::default());
  assert_eq!(
    read.rig.bones[1],
    RigBone {
      name: String::from("tail_1"),
      surface: Some(String::from("creatures\\tail")),
      mass: 2.5,
      center_of_mass: [-0.5, 0.25, -1.0],
      ignores_rays: true,
      is_removed_on_break: true,
      joint: RigJoint {
        kind: RigJointKind::Free,
        ..RigJoint::default()
      },
      ..RigBone::default()
    }
  );
  assert_eq!(read.rig.bones[2].mass, 0.0);
  assert_eq!(read.skipped, ["jaw"]);
}

#[test]
fn makes_masks_of_several_partitions_and_none_of_the_whole_body() {
  let sources: Vec<VisualBone> = create_bones();
  let bones: ModelBones<'_> = ModelBones::new(&sources);
  let whole: RigReader = RigReader::read(&bones, &create_binds(), &[part("default", &["root", "tail 1"])]);
  let split: RigReader = RigReader::read(
    &bones,
    &create_binds(),
    &[
      part("Leg 1", &["TAIL 1", "root"]),
      part("torso", &["wing"]),
      part("leg_1", &["jaw"]),
    ],
  );

  assert!(whole.rig.masks.is_empty());
  assert_eq!(split.rig.masks.len(), 2);
  assert_eq!(split.rig.masks[0].name, "leg_1_2");
  assert_eq!(split.rig.masks[0].bones, ["root", "tail_1"]);
  assert_eq!(split.rig.masks[1].name, "leg_1");
}
