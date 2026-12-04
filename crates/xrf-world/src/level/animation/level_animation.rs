use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer::{RenderSceneUpdate, RenderWorkers, StaticObjectProxy};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::{AnimatedSkeleton, AnimationClip};

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::model_animations::ModelAnimations;
use crate::level::animation::skinned_object::SkinnedObject;

/// The skinned objects standing in a level's scene and how they are posed: each one's skeleton and place, and either
/// the cycles its host plays on it, mixed every frame, or the pose asked of the scene, which an object posts only until
/// it stands as asked.
pub(crate) struct LevelAnimation {
  objects: HashMap<ProxyHandle<StaticObjectProxy>, SkinnedObject>,
  animations: ModelAnimations,
  pose: WorldModelPose,
  /// Every object's bones as segments in renderer space, made again only when one moves, comes or goes.
  segments: Arc<[(Vec3, Vec3)]>,
  is_segments_stale: bool,
}

impl LevelAnimation {
  pub(crate) fn new(workers: &RenderWorkers) -> Self {
    Self {
      objects: HashMap::new(),
      animations: ModelAnimations::new(workers),
      pose: WorldModelPose::default(),
      segments: Arc::from([]),
      is_segments_stale: false,
    }
  }

  /// Stands every skinned object its host does not animate as asked from the next frame on.
  pub(crate) fn set_pose(&mut self, pose: &WorldModelPose) {
    if self.pose != *pose {
      self.pose = pose.clone();
    }
  }

  /// Poses an object newly standing in the scene.
  pub(crate) fn add(&mut self, object: ProxyHandle<StaticObjectProxy>, skinned: SkinnedObject) {
    self.objects.insert(object, skinned);
    self.is_segments_stale = true;
  }

  pub(crate) fn remove(&mut self, object: ProxyHandle<StaticObjectProxy>) {
    self.is_segments_stale |= self.objects.remove(&object).is_some();
  }

  /// Moves an object's bones along with it to where `transform` stands it.
  pub(crate) fn place(&mut self, object: ProxyHandle<StaticObjectProxy>, transform: Mat4) {
    if let Some(skinned) = self.objects.get_mut(&object) {
      skinned.transform = transform;
      self.is_segments_stale = true;
    }
  }

  /// Plays `motion` at `rate` on an animated object from this frame, as its host names it; ignored for one its host
  /// does not animate.
  pub(crate) fn cue(&mut self, object: ProxyHandle<StaticObjectProxy>, motion: &Arc<str>, rate: f32) {
    if let Some(skinned) = self.objects.get_mut(&object).filter(|skinned| skinned.mixer.is_some()) {
      skinned.cycles.push((Arc::clone(motion), rate));
    }
  }

  /// Posts the bone matrices of each skinned object whose pose changes this frame, `step` after the last, and the last
  /// frame's beside them: an animated one's cycles played on and mixed, else one where the scene's pose or its motion's
  /// arrival changed, or one new or still settling, until it stands as asked. A skeleton or motion still on its way
  /// poses the bind pose meanwhile.
  pub(crate) fn pose(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    source: &Arc<dyn WorldLevelSource>,
    step: Duration,
  ) {
    let Self {
      objects,
      animations,
      pose,
      ..
    } = self;
    let mut is_moved: bool = false;

    for (handle, object) in objects.iter_mut() {
      let transforms: Option<Vec<f32>> = match object.mixer.as_mut() {
        Some(mixer) => {
          let skeleton: Option<&Arc<AnimatedSkeleton>> = animations.get(source, &object.visual);

          for (motion, rate) in object.cycles.drain(..) {
            if let Some(clip) = skeleton.and_then(|skeleton| skeleton.find_clip(&motion)) {
              mixer.play(&clip, rate);
            }
          }

          if mixer.is_empty() && object.skeleton.is_settled() {
            continue;
          }

          mixer.advance(step.as_secs_f32());
          skeleton
            .filter(|_| !mixer.is_empty())
            .map(|skeleton| mixer.pose(skeleton))
        }
        None => {
          let posed: Option<(Arc<AnimatedSkeleton>, AnimationClip)> = pose.motion.as_deref().and_then(|motion| {
            let skeleton: &Arc<AnimatedSkeleton> = animations.get(source, &object.visual)?;

            Some((Arc::clone(skeleton), skeleton.find_clip(motion)?))
          });
          let asked: (WorldModelPose, bool) = (pose.clone(), posed.is_some());

          if object.posed.as_ref() == Some(&asked) && object.skeleton.is_settled() {
            continue;
          }

          object.posed = Some(asked);
          posed
            .filter(|(_, clip)| pose.frame < clip.count_frames())
            .map(|(skeleton, clip)| skeleton.pose_clip(&clip, AnimationClip::get_frame_time(pose.frame)))
        }
      };
      let hidden: &[u32] = if object.mixer.is_some() {
        &[]
      } else {
        &pose.hidden_bones
      };
      let (current, previous) = object.skeleton.pose(transforms.as_deref(), hidden);

      updates.push(RenderSceneUpdate::PoseObject {
        handle: *handle,
        current,
        previous,
      });
      is_moved = true;
    }

    if is_moved || self.is_segments_stale {
      self.segments = self.collect_segments();
      self.is_segments_stale = false;
    }
  }

  /// Every skinned object's bones as segments in renderer space, child then parent, where this frame poses them.
  pub(crate) fn list_segments(&self) -> Arc<[(Vec3, Vec3)]> {
    Arc::clone(&self.segments)
  }

  fn collect_segments(&self) -> Arc<[(Vec3, Vec3)]> {
    self
      .objects
      .values()
      .flat_map(|object| {
        let place: Mat4 = object.transform;

        object
          .skeleton
          .list_segments()
          .into_iter()
          .map(move |(child, parent)| (place.transform_point3(child), place.transform_point3(parent)))
      })
      .collect()
  }
}
