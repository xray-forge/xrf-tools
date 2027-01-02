use std::sync::Arc;
use std::time::Duration;

use xray_animation_envelope::AnimationPlayback;
use xray_anm::{AnmFile, AnmPose};
use xrf_math::glam::{Mat4, Vec3};
use xrf_streaming::LoadWorkers;
use xrf_visual::VisualTransform;

use crate::host::world_level_part::WorldLevelPart;
use crate::host::world_level_parts::WorldLevelParts;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::effects::object_motion_pose::ObjectMotionPose;
use crate::level::loading::loader_slot::LoaderSlot;
use crate::level::loading::loader_slots::LoaderSlots;

/// Object motions followed by a level's moving zones, each read once on a loader thread when first requested.
///
/// They loop from the moment the level began opening, as `CObjectAnimator::Play(true)` at spawn. All zones share one
/// clock, so a zone's idle effect and idle light move together.
pub(crate) struct LevelObjectMotions {
  source: Arc<dyn WorldSceneSource>,
  workers: LoadWorkers,
  motions: LoaderSlots<AnmFile>,
  /// Level's clock at this frame and at the last one.
  now: Duration,
  previous: Duration,
}

impl LevelObjectMotions {
  pub(crate) fn new(source: &Arc<dyn WorldSceneSource>, workers: &LoadWorkers) -> Self {
    Self {
      source: Arc::clone(source),
      workers: workers.clone(),
      motions: LoaderSlots::default(),
      now: Duration::ZERO,
      previous: Duration::ZERO,
    }
  }

  /// Reads from `source`, a newer source of the same level, from now on.
  ///
  /// When `reload` names the motions, those already read are dropped and read again on their next request.
  pub(crate) fn follow(&mut self, source: &Arc<dyn WorldSceneSource>, reload: WorldLevelParts) {
    self.source = Arc::clone(source);

    if reload.contains(WorldLevelPart::Motions) {
      self.motions = LoaderSlots::default();
    }
  }

  /// Advances to `now` on the level's clock.
  pub(crate) fn prepare(&mut self, now: Duration) {
    self.previous = self.now;
    self.now = now;
  }

  /// Returns the pose of a motion this frame in engine space and its speed since the last frame
  /// (`CCustomZone::OnMove`).
  ///
  /// `None` while the motion is read or if it cannot be, which leaves the object in place.
  pub(crate) fn get_pose(&mut self, name: &str) -> Option<ObjectMotionPose> {
    let (now, previous) = (self.now, self.previous);
    let motion: &AnmFile = self.get(name)?;
    let (looped, looped_before): (f32, f32) = (
      motion.get_played_time(now, AnimationPlayback::Looped),
      motion.get_played_time(previous, AnimationPlayback::Looped),
    );
    let AnmPose { position, rotation } = motion.evaluate(looped);
    let transform: Mat4 =
      Mat4::from_cols_array(&VisualTransform::of_motion(&position, &rotation).mirrored().to_matrix());
    let elapsed: f32 = now.saturating_sub(previous).as_secs_f32();
    // Across the loop's seam the two times are at opposite ends, so measure over this frame's stretch ahead instead of
    // the whole path back to the start.
    let (from, to) = if looped_before > looped {
      (position, motion.evaluate_position(looped + elapsed))
    } else {
      (motion.evaluate_position(looped_before), position)
    };
    let velocity: Vec3 = if elapsed > 0.0 {
      (Vec3::from(to) - Vec3::from(from)) / elapsed
    } else {
      Vec3::ZERO
    };

    Some(ObjectMotionPose { transform, velocity })
  }

  /// Returns whether the motion `name` is still being read.
  #[cfg(test)]
  pub(crate) fn is_pending(&self, name: &str) -> bool {
    self.motions.is_pending(name)
  }

  /// Returns the motion `name` once it is read, requesting it on the first call.
  fn get(&mut self, name: &str) -> Option<&AnmFile> {
    let (source, workers) = (&self.source, &self.workers);

    self.motions.get(name, || {
      let (source, name) = (Arc::clone(source), name.to_owned());

      LoaderSlot::spawn(
        workers,
        "object motion",
        &source.launch_inputs(workers, WorldLevelRead::ObjectMotions),
        move || {
          source
            .read_object_motion(&name)
            .inspect_err(|error| log::warn!("Object motion '{name}' cannot be played: {error}"))
            .ok()
        },
      )
    })
  }
}
