use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderObject, RenderSceneUpdate};
use xrf_renderer_core::{ProxyAllocator, ProxyHandle};
use xrf_visual::AnimationMixer;

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::animation::skinned_object::SkinnedObject;
use crate::tests::fixtures::TestLevelSource;
use crate::tests::test_workers::create_workers;

fn count_posed(animation: &mut LevelAnimation, source: &Arc<dyn WorldLevelSource>) -> usize {
  let mut updates: Vec<RenderSceneUpdate> = Vec::new();

  animation.pose(&mut updates, source, Duration::from_millis(16));
  updates
    .iter()
    .filter(|update| matches!(update, RenderSceneUpdate::PoseObject { .. }))
    .count()
}

fn skinned(mixer: Option<AnimationMixer>) -> SkinnedObject {
  let skeleton: WorldModelSkeleton = WorldModelSkeleton {
    binds: vec![1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
    pairs: vec![(0, 0)],
  };

  SkinnedObject::new(&skeleton, &Arc::from("stalker"), Mat4::IDENTITY).with_mixer(mixer)
}

fn walk(play: u64) -> WorldHostCycle {
  WorldHostCycle {
    key: WorldObjectKey::new(1),
    motion: Arc::from("stand_walk_fwd_0"),
    fallback: Some(Arc::from("idle")),
    rate: 1.0,
    play,
  }
}

// The frame after a change also carries the last frame's matrices, so a pose settles one frame later.
#[test]
fn posts_a_pose_only_until_it_settles() {
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource::default());
  let mut animation: LevelAnimation = LevelAnimation::new(&create_workers());
  let mut handles: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let object: ProxyHandle<RenderObject> = handles.allocate();

  animation.add(object, skinned(None));

  assert_eq!(count_posed(&mut animation, &source), 1, "a new object is posed");
  assert_eq!(count_posed(&mut animation, &source), 0, "its first pose drew as itself");

  animation.set_pose(&WorldModelPose {
    hidden_bones: vec![0],
    ..WorldModelPose::default()
  });

  assert_eq!(count_posed(&mut animation, &source), 1, "a new pose is posted");
  assert_eq!(
    count_posed(&mut animation, &source),
    1,
    "and once more, as the last frame's"
  );
  assert_eq!(count_posed(&mut animation, &source), 0, "then it stands as asked");
}

// Only the skeleton overlay reads the segments.
#[test]
fn collects_segments_only_while_a_skeleton_is_drawn() {
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource::default());
  let mut animation: LevelAnimation = LevelAnimation::new(&create_workers());
  let mut handles: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let object: ProxyHandle<RenderObject> = handles.allocate();

  animation.add(object, skinned(None));
  count_posed(&mut animation, &source);

  assert!(animation.list_segments().is_empty());

  // Moved while no segments were collected, then at rest.
  animation.place(object, Mat4::from_translation(Vec3::X));
  count_posed(&mut animation, &source);
  animation.set_skeleton_drawn(true);

  assert_eq!(count_posed(&mut animation, &source), 0, "nothing moves");
  assert_eq!(*animation.list_segments(), [(Vec3::X, Vec3::X)]);

  animation.set_skeleton_drawn(false);

  assert!(animation.list_segments().is_empty());
}

// The scene's pose and the host's cycles have no effect while the skeleton is missing.
#[test]
fn stands_an_animated_object_without_a_skeleton_in_its_bind_pose_once() {
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource::default());
  let mut animation: LevelAnimation = LevelAnimation::new(&create_workers());
  let mut handles: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let object: ProxyHandle<RenderObject> = handles.allocate();

  animation.add(object, skinned(Some(AnimationMixer::default())));
  animation.cue(object, walk(0));

  assert_eq!(count_posed(&mut animation, &source), 1, "a new object is posed");

  animation.cue(object, walk(1));
  animation.set_pose(&WorldModelPose {
    hidden_bones: vec![0],
    ..WorldModelPose::default()
  });

  assert_eq!(count_posed(&mut animation, &source), 0, "nothing plays on it");
}

// The same `Arc` of bones costs nothing; without bones the host's cycles play again.
#[test]
fn stands_an_animated_object_by_the_bones_its_host_gives_until_it_gives_none() {
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource::default());
  let mut animation: LevelAnimation = LevelAnimation::new(&create_workers());
  let mut handles: ProxyAllocator<RenderObject> = ProxyAllocator::new();
  let object: ProxyHandle<RenderObject> = handles.allocate();
  let stand = |x: f32| -> Arc<[Mat4]> { Arc::from([Mat4::from_translation(Vec3::X * x)]) };
  let give = |bones: Option<&Arc<[Mat4]>>, animation: &mut LevelAnimation| {
    if let Some(bones) = bones {
      animation.stand(object, Arc::clone(bones));
    }

    count_posed(animation, &source)
  };
  let (lying, moved): (Arc<[Mat4]>, Arc<[Mat4]>) = (stand(1.0), stand(2.0));

  animation.add(object, skinned(Some(AnimationMixer::default())));
  give(None, &mut animation);

  assert_eq!(give(Some(&lying), &mut animation), 1, "it moves");
  assert_eq!(
    give(Some(&lying), &mut animation),
    1,
    "and once more, as the last frame's"
  );
  assert_eq!(give(Some(&lying), &mut animation), 0, "then it lies");
  assert_eq!(give(Some(&moved), &mut animation), 1, "other bones move it again");
  assert_eq!(give(None, &mut animation), 1, "none leave it to its cycles");
}

// A preloaded skeleton counts as read although nothing poses on it.
#[test]
fn takes_in_a_skeleton_read_ahead_though_nothing_poses_on_it() {
  let source: Arc<dyn WorldLevelSource> = Arc::new(TestLevelSource::default());
  let mut animation: LevelAnimation = LevelAnimation::new(&create_workers());
  let started: Instant = Instant::now();

  animation.preload_skeleton(&source, "dog");

  while animation.count_pending_skeletons() > 0 && started.elapsed() < Duration::from_secs(5) {
    animation.take_skeletons();
  }

  assert_eq!(animation.count_pending_skeletons(), 0);
}
