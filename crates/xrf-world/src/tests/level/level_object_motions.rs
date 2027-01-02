use std::sync::Arc;
use std::time::{Duration, Instant};

use xray_animation_envelope::{AnimationEnvelope, AnimationKey, AnimationShape};
use xray_anm::AnmFile;
use xrf_collections::HashMap;
use xrf_math::glam::{Mat4, Vec3};

use crate::host::world_level_part::WorldLevelPart;
use crate::host::world_level_parts::WorldLevelParts;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::effects::level_object_motions::LevelObjectMotions;
use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::tests::fixtures::TestLevelSource;
use crate::tests::test_workers::create_workers;

/// Two seconds that move the object 3 metres per second along x.
pub(crate) fn create_line_motion() -> AnmFile {
  let key = |time: f32, value: f32| AnimationKey {
    value,
    time,
    shape: AnimationShape::Stepped,
    ..AnimationKey::default()
  };
  let still = AnimationEnvelope::default;

  AnmFile {
    name: String::new(),
    frame_start: 0,
    frame_end: 60,
    fps: 30.0,
    version: AnmFile::CURRENT_VERSION,
    channels: [
      AnimationEnvelope {
        keys: vec![
          key(0.0, 0.0),
          AnimationKey {
            shape: AnimationShape::Linear,
            ..key(2.0, 6.0)
          },
        ],
        ..AnimationEnvelope::default()
      },
      still(),
      still(),
      still(),
      still(),
      still(),
    ],
  }
}

fn create_source() -> Arc<dyn WorldSceneSource> {
  Arc::new(TestLevelSource {
    motions: HashMap::from([(String::from("line.anm"), create_line_motion())]),
    ..TestLevelSource::default()
  })
}

fn read(motions: &mut LevelObjectMotions, name: &str) -> Option<ObjectMotionPose> {
  let started: Instant = Instant::now();

  loop {
    if let Some(pose) = motions.get_pose(name) {
      return Some(pose);
    }

    if started.elapsed() > Duration::from_secs(5) {
      return None;
    }

    std::thread::sleep(Duration::from_millis(5));
  }
}

// At 1.5 s the object is 4.5 m along x, having moved 1.5 m in the half second since the last frame.
#[test]
fn moves_an_object_along_its_motion_with_its_velocity() {
  let source: Arc<dyn WorldSceneSource> = create_source();
  let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &create_workers());

  motions.prepare(Duration::from_millis(1000));
  motions.prepare(Duration::from_millis(1500));

  let pose: ObjectMotionPose = read(&mut motions, "line.anm").expect("the motion to be read");

  assert!(
    pose
      .transform
      .w_axis
      .truncate()
      .abs_diff_eq(Vec3::new(4.5, 0.0, 0.0), 1e-4)
  );
  assert!(pose.velocity.abs_diff_eq(Vec3::new(3.0, 0.0, 0.0), 1e-3));
}

// The two-second motion wraps between 1.9 s and 2.1 s; the velocity must not point back across the seam.
#[test]
fn keeps_an_object_s_velocity_across_its_loop_s_seam() {
  let source: Arc<dyn WorldSceneSource> = create_source();
  let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &create_workers());

  motions.prepare(Duration::from_millis(1900));
  motions.prepare(Duration::from_millis(2100));

  let velocity: Vec3 = read(&mut motions, "line.anm").expect("the motion to be read").velocity;

  assert!(velocity.abs_diff_eq(Vec3::new(3.0, 0.0, 0.0), 1e-3), "{velocity}");
}

fn create_still_source() -> Arc<dyn WorldSceneSource> {
  let mut still: AnmFile = create_line_motion();

  still.channels[0].keys.truncate(1);

  Arc::new(TestLevelSource {
    motions: HashMap::from([(String::from("line.anm"), still)]),
    ..TestLevelSource::default()
  })
}

#[test]
fn reads_its_motions_again_from_a_next_source_only_when_told() {
  let source: Arc<dyn WorldSceneSource> = create_source();
  let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &create_workers());

  motions.prepare(Duration::from_millis(1000));
  read(&mut motions, "line.anm").expect("the motion to be read");

  motions.follow(&create_still_source(), WorldLevelParts::NONE);

  let kept: Mat4 = read(&mut motions, "line.anm")
    .expect("the motion read before")
    .transform;

  assert!(kept.w_axis.truncate().abs_diff_eq(Vec3::new(3.0, 0.0, 0.0), 1e-4));

  motions.follow(
    &create_still_source(),
    WorldLevelParts::NONE.with(WorldLevelPart::Motions),
  );

  let reread: Mat4 = read(&mut motions, "line.anm").expect("the motion read again").transform;

  assert!(reread.w_axis.truncate().abs_diff_eq(Vec3::ZERO, 1e-4), "{reread}");
}

#[test]
fn leaves_an_object_standing_without_its_motion() {
  let source: Arc<dyn WorldSceneSource> = create_source();
  let mut motions: LevelObjectMotions = LevelObjectMotions::new(&source, &create_workers());

  motions.prepare(Duration::from_millis(1000));

  let started: Instant = Instant::now();

  while motions.get_pose("gone.anm").is_none()
    && motions.is_pending("gone.anm")
    && started.elapsed() < Duration::from_secs(5)
  {
    std::thread::sleep(Duration::from_millis(5));
  }

  assert!(!motions.is_pending("gone.anm"));
  assert!(motions.get_pose("gone.anm").is_none());
}
