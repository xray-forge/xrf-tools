//! Tests of motion lookup, partitions, root locking and bone visibility of a skeleton.

use std::sync::Arc;

use xrf_math::{Affine3d, Quaternion, Vector3d};
use xrf_skeleton::{Bone, Clip, ClipMask, ClipSet, ClipTrack, Skeleton};

use crate::animation::animated_skeleton::AnimatedSkeleton;
use crate::animation::animation_clip::AnimationClip;
use crate::animation::animation_library::AnimationLibrary;
use crate::animation::animation_mixer::AnimationMixer;
use crate::animation::bone_visibility::BoneVisibility;
use crate::animation::tests::fixtures::definition;
use crate::data::visual::skeleton::visual_transform::VisualTransform;

/// Creates a library of a leg's mask and a spine's, with clips that hold both bones still.
fn library(clips: &[(&str, Option<u16>)]) -> AnimationLibrary {
  let mask = |name: &str, bone: &str| ClipMask {
    name: String::from(name),
    bones: vec![String::from(bone)],
  };
  let held: ClipTrack = ClipTrack {
    rotations: vec![Quaternion::IDENTITY],
    translations: vec![Vector3d::ZERO],
    scales: Vec::new(),
  };

  AnimationLibrary::new(ClipSet {
    masks: vec![mask("legs", "l_leg"), mask("torso", "spine")],
    bones: vec![String::from("l_leg"), String::from("spine")],
    tracks: Box::new(vec![vec![held; 2]; clips.len()]),
    clips: clips
      .iter()
      .map(|(name, mask)| Clip {
        mask: *mask,
        ..definition(name, 1)
      })
      .collect(),
  })
}

fn skeleton(libraries: Vec<Arc<AnimationLibrary>>) -> AnimatedSkeleton {
  let bind: Affine3d = Affine3d::IDENTITY.with_translation(Vector3d::Y);

  AnimatedSkeleton::new(
    Skeleton {
      bones: vec![
        Bone::new("spine", None, bind),
        Bone::new("L_Leg", Some(0), bind),
        Bone::new("head", Some(0), bind),
      ],
    },
    libraries,
  )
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
fn scales_a_bone_along_its_own_axes_with_everything_under_it() {
  let track = |scales: Vec<Vector3d>| ClipTrack {
    rotations: vec![Quaternion::IDENTITY],
    translations: vec![Vector3d::new(1.0, 1.0, 0.0)],
    scales,
  };
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(AnimationLibrary::new(ClipSet {
    clips: vec![definition("grow", 1)],
    masks: Vec::new(),
    bones: vec![String::from("spine"), String::from("l_leg")],
    tracks: Box::new(vec![vec![track(vec![Vector3d::new(2.0, 3.0, 4.0)]), track(Vec::new())]]),
  }))]);
  let clip: AnimationClip = skeleton.find_clip("grow").expect("expect the motion found");
  let pose: Vec<f32> = skeleton.pose_clip(&clip, 0.0);

  assert_eq!(
    pose[..VisualTransform::FLOATS],
    [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0, 1.0, 1.0, 0.0]
  );
  assert_eq!(
    pose[VisualTransform::FLOATS..2 * VisualTransform::FLOATS],
    [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 4.0, 3.0, 4.0, 0.0]
  );
}

#[test]
fn plays_a_motion_on_its_own_partition_and_one_naming_none_on_every_partition() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("legs_walk", Some(0)), ("idle", None)]))]);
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
fn takes_the_partitions_of_the_last_library_that_has_any() {
  let empty = |bones: &[&str]| {
    Arc::new(AnimationLibrary::new(ClipSet {
      masks: bones
        .iter()
        .map(|bone| ClipMask {
          name: String::from(*bone),
          bones: vec![String::from(*bone)],
        })
        .collect(),
      bones: Vec::new(),
      tracks: Box::new(Vec::<Vec<ClipTrack>>::new()),
      clips: Vec::new(),
    }))
  };
  let skeleton: AnimatedSkeleton = skeleton(vec![
    empty(&["spine", "l_leg"]),
    Arc::new(library(&[("idle", None)])),
    empty(&[]),
  ]);

  assert_eq!(
    (skeleton.get_partition(0), skeleton.get_partition(1)),
    (Some(1), Some(0))
  );
}

#[test]
fn drives_each_bone_by_name_blind_to_case_and_leaves_one_no_partition_holds_unposed() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("idle", None)]))]);
  let idle: AnimationClip = skeleton.find_clip("idle").expect("expect the motion found");

  assert!(idle.sample(0, 0.0).is_some());
  assert!(idle.sample(1, 0.0).is_some());
  assert_eq!(idle.sample(2, 0.0), None);
  assert_eq!(skeleton.pose_clip(&idle, 0.0).len(), 3 * VisualTransform::FLOATS);
}

// Every bone has the same bind, so the head under a locked root stands where the free root does.
#[test]
fn stands_a_locked_root_at_the_origin_and_the_bones_below_it_from_there() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("idle", None)]))]);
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

// The legs' motion also has keys for the spine, which must not be used on the torso's partition.
#[test]
fn poses_each_bone_by_the_clip_selected_for_its_partition_and_the_rest_at_their_binds() {
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[
    ("legs_walk", Some(0)),
    ("torso_walk", Some(1)),
  ]))]);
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
    Arc::new(library(&[("idle", Some(0))])),
    Arc::new(library(&[("idle", Some(1)), ("walk", Some(0))])),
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
  let skeleton: AnimatedSkeleton = skeleton(vec![Arc::new(library(&[("Stand_Idle_0", Some(0))]))]);

  assert!(skeleton.find_clip("stand_idle_0").is_some());
  assert!(skeleton.find_clip("Stand_Idle_0").is_none());
}
