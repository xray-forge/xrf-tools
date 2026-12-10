//! Holds how a skeleton finds what it plays: motions by name across its libraries, each bone by name in their
//! partitions, and a motion naming no partition played on every one; how a locked root poses; and which bones a
//! visibility list hides.

use std::sync::Arc;

use xrf_ogf::fixtures::OgfSkeletonFixture;
use xrf_ogf::{OgfBone, OgfBoneIkData};
use xrf_skeleton::{
  SkeletonMotion, SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
};

use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_clip::AnimationClip;
use crate::animation::animation_library::AnimationLibrary;
use crate::animation::animation_mixer::AnimationMixer;
use crate::animation::bone_visibility::BoneVisibility;
use crate::animation::tests::fixtures::definition;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::tests::fixtures::{bones, vector};

/// A held key run for one bone: a rotation key and an offset, and no checksum.
fn held_run() -> Vec<u8> {
  std::iter::once(1 << 1).chain([0; 8 + 12]).collect()
}

/// A library of two partitions, `legs` holding `L_Leg` and `torso` holding `spine`, and a motion per name, each holding
/// its keys where `bone_or_part` says.
fn library(motions: &[(&str, u16)]) -> AnimationLibrary {
  let parts: Vec<SkeletonPart> = vec![
    SkeletonPart {
      name: String::from("legs"),
      bones: vec![SkeletonPartBone {
        name: String::from("l_leg"),
        run: 0,
      }],
    },
    SkeletonPart {
      name: String::from("torso"),
      bones: vec![SkeletonPartBone {
        name: String::from("spine"),
        run: 1,
      }],
    },
  ];

  AnimationLibrary::new(SkeletonMotionBank {
    version: SkeletonMotionBank::MAXIMUM_VERSION,
    parts,
    motions: motions
      .iter()
      .map(|(name, part)| SkeletonMotion {
        definition: SkeletonMotionDefinition {
          bone_or_part: *part,
          ..definition(name, 0)
        },
        payload: SkeletonMotionPayload {
          label: String::from(*name),
          count: 1,
          keys: [held_run(), held_run()].concat(),
        },
      })
      .collect(),
  })
}

fn skeleton(libraries: Vec<Arc<AnimationLibrary>>) -> AnimatedSkeleton {
  let bones: Vec<OgfBone> = bones(&[("spine", ""), ("L_Leg", "spine"), ("head", "spine")]).bones;
  let binds: Vec<OgfBoneIkData> = (0..3)
    .map(|_| OgfSkeletonFixture::render_bind(vector(0.0, 0.0, 0.0), vector(0.0, 1.0, 0.0)))
    .collect();

  AnimatedSkeleton::new(&bones, &binds, libraries).expect("expect the binds to pair with the bones")
}

fn shown(bone: &str) -> BoneVisibility {
  BoneVisibility {
    bone: Arc::from(bone),
    is_visible: true,
  }
}

fn hidden(bone: &str) -> BoneVisibility {
  BoneVisibility {
    bone: Arc::from(bone),
    is_visible: false,
  }
}

// Hiding a bone hides everything under it, a later entry overrides an earlier one, names are blind to case, and a name
// no bone has sets nothing.
#[test]
fn hides_a_bone_with_everything_under_it_in_the_order_asked() {
  let skeleton: AnimatedSkeleton = skeleton(Vec::new());

  assert_eq!(skeleton.list_hidden_bones(&[]), Vec::<u32>::new());
  assert_eq!(skeleton.list_hidden_bones(&[hidden("SPINE")]), [0, 1, 2]);
  assert_eq!(skeleton.list_hidden_bones(&[hidden("l_leg")]), [1]);
  assert_eq!(skeleton.list_hidden_bones(&[hidden("spine"), shown("head")]), [0, 1]);
  assert_eq!(
    skeleton.list_hidden_bones(&[hidden("head"), shown("spine")]),
    Vec::<u32>::new()
  );
  assert_eq!(skeleton.list_hidden_bones(&[hidden("wpn_scope")]), Vec::<u32>::new());
}

#[test]
fn plays_a_motion_on_its_own_partition_and_one_naming_none_on_every_partition() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("legs_walk", 0), ("idle", u16::MAX)]))]);
  let walk: AnimationClip = skeleton.find_clip("legs_walk").expect("expect the motion found");
  let idle: AnimationClip = skeleton.find_clip("idle").expect("expect the motion found");

  assert_eq!(walk.get_partitions(), [Some(0)]);
  assert_eq!(idle.get_partitions(), [Some(0), Some(1)]);
  assert_eq!(
    (0..3).map(|bone| skeleton.get_partition(bone)).collect::<Vec<_>>(),
    [Some(1), Some(0), None]
  );
}

#[test]
fn drives_each_bone_by_name_blind_to_case_and_leaves_one_no_partition_holds_unposed() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("idle", u16::MAX)]))]);
  let idle: AnimationClip = skeleton.find_clip("idle").expect("expect the motion found");

  assert!(idle.sample(0, 0.0).is_some());
  assert!(idle.sample(1, 0.0).is_some());
  assert_eq!(idle.sample(2, 0.0), None);
  assert_eq!(skeleton.pose_clip(&idle, 0.0).len(), 3 * VisualTransform::FLOATS);
}

// A locked root stands at the origin rather than at its bind, and the bones below it stand from there: the head's model
// transform is then its local bind alone, which is where the unlocked root, at its own bind, stands.
#[test]
fn stands_a_locked_root_at_the_origin_and_the_bones_below_it_from_there() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("idle", u16::MAX)]))]);
  let mut mixer: AnimationMixer = AnimationMixer::default();
  let free: Vec<f32> = mixer.pose(&skeleton);

  mixer.set_root_locked(true);

  let locked: Vec<f32> = mixer.pose(&skeleton);
  let bone = |pose: &[f32], index: usize| -> Vec<f32> {
    pose[index * VisualTransform::FLOATS..(index + 1) * VisualTransform::FLOATS].to_vec()
  };

  assert_eq!(
    bone(&locked, 0),
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
  );
  assert_ne!(bone(&free, 0), bone(&locked, 0), "the root's bind turns it");
  assert_eq!(bone(&locked, 2), bone(&free, 0));
}

// The legs' motion keys both bones, but posed on its partition alone it drives the leg only: the spine keeps its bind,
// as the mixer would with the torso's cycle absent.
#[test]
fn poses_each_bone_by_the_clip_selected_for_its_partition_and_the_rest_at_their_binds() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("legs_walk", 0), ("torso_walk", 1)]))]);
  let legs: AnimationClip = skeleton.find_clip("legs_walk").expect("expect the motion found");
  let torso: AnimationClip = skeleton.find_clip("torso_walk").expect("expect the motion found");
  let bone = |pose: &[f32], index: usize| -> Vec<f32> {
    pose[index * VisualTransform::FLOATS..(index + 1) * VisualTransform::FLOATS].to_vec()
  };
  let unposed: Vec<f32> = skeleton.pose_partitions(|_| None);
  let legs_only: Vec<f32> = skeleton.pose_partitions(|partition| legs.covers(partition).then_some((&legs, 0.0)));
  let both: Vec<f32> = skeleton.pose_partitions(|partition| {
    [&legs, &torso]
      .into_iter()
      .find(|clip| clip.covers(partition))
      .map(|clip| (clip, 0.0))
  });

  assert_eq!(bone(&legs_only, 0), bone(&unposed, 0), "the spine is not the legs'");
  assert_ne!(bone(&legs_only, 1), bone(&unposed, 1), "the leg is");
  assert_eq!(bone(&both, 0), bone(&skeleton.pose_clip(&torso, 0.0), 0));
  assert_eq!(
    skeleton.pose_partitions(|_| Some((&legs, 10.0))).len(),
    3 * VisualTransform::FLOATS
  );
}

#[test]
fn finds_a_motion_in_the_first_library_holding_it_and_lists_each_name_once() {
  let skeleton: AnimatedSkeleton = skeleton(vec![
    Arc::new(library(&[("idle", 0)])),
    Arc::new(library(&[("idle", 1), ("walk", 0)])),
  ]);

  assert_eq!(
    skeleton
      .find_clip("idle")
      .expect("expect the motion found")
      .get_partitions(),
    [Some(0)]
  );
  assert_eq!(skeleton.list_motions(), ["idle", "walk"]);
  assert!(skeleton.find_clip("run").is_none());
}

#[test]
fn finds_a_motion_by_its_name_lowercased_as_the_engine_keys_it_and_the_query_unchanged() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("Stand_Idle_0", 0)]))]);

  assert!(skeleton.find_clip("stand_idle_0").is_some());
  assert!(skeleton.find_clip("Stand_Idle_0").is_none());
}
