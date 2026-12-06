use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer::{RenderSceneUpdate, RenderWorkers, StaticObjectProxy, StaticObjectTransform};
use xrf_renderer_core::ProxyHandle;
use xrf_visual::{AnimatedSkeleton, AnimationClip};

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::attached_object::AttachedObject;
use crate::level::animation::model_animations::ModelAnimations;
use crate::level::animation::skinned_object::SkinnedObject;

/// The skinned objects standing in a level's scene and how they are posed: each one's skeleton and place, and either
/// the cycles its host plays on it, mixed every frame, or the pose asked of the scene, which an object posts only until
/// it stands as asked. Objects hanging from a bone of one follow it.
pub(crate) struct LevelAnimation {
  objects: HashMap<ProxyHandle<StaticObjectProxy>, SkinnedObject>,
  /// Objects hanging from a skinned object's bone, by their own handle.
  attached: HashMap<ProxyHandle<StaticObjectProxy>, AttachedObject>,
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
      attached: HashMap::new(),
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
    self.attached.remove(&object);
  }

  /// Hangs an object standing in the scene from the bone of `parent` its attachment names, `offset` from it, placing it
  /// there from this frame on, its own root held at its place where the attachment locks it; asked again, only the
  /// offset changes unless the bone or parent does.
  pub(crate) fn attach(
    &mut self,
    object: ProxyHandle<StaticObjectProxy>,
    parent: ProxyHandle<StaticObjectProxy>,
    (attachment, offset): (&WorldHostAttachment, Mat4),
  ) {
    match self.attached.get_mut(&object) {
      Some(attached) if attached.is_same_bone(parent, &attachment.bone) => attached.offset = offset,
      _ => {
        self
          .attached
          .insert(object, AttachedObject::new(parent, (&attachment.bone, offset)));
      }
    }

    if let Some(mixer) = self.objects.get_mut(&object).and_then(|skinned| skinned.mixer.as_mut()) {
      mixer.set_root_locked(attachment.is_root_locked);
    }
  }

  /// Moves an object's bones along with it to where `transform` stands it.
  pub(crate) fn place(&mut self, object: ProxyHandle<StaticObjectProxy>, transform: Mat4) {
    if let Some(skinned) = self.objects.get_mut(&object) {
      skinned.transform = transform;
      self.is_segments_stale = true;
    }
  }

  /// Plays a cycle on an animated object from this frame as its host names it, from its start when its `play` differs
  /// from the start it last played under; ignored for one its host does not animate.
  pub(crate) fn cue(&mut self, object: ProxyHandle<StaticObjectProxy>, cycle: WorldHostCycle) {
    if let Some(skinned) = self.objects.get_mut(&object).filter(|skinned| skinned.mixer.is_some()) {
      skinned.cycles.push(cycle);
    }
  }

  /// Posts the bone matrices of each skinned object whose pose changes this frame, `step` after the last, and the last
  /// frame's beside them: an animated one's cycles played on and mixed, else one where the scene's pose or its motion's
  /// arrival changed, or one new or still settling, until it stands as asked. A skeleton or motion still on its way
  /// poses the bind pose meanwhile. The bones its host hides collapse from the frame its skeleton is read, an object
  /// the scene poses hiding the scene's as well.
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
      let mut is_newly_hidden: bool = false;

      if object.hidden_bones.is_none()
        && let Some(skeleton) = animations.get(source, &object.visual)
      {
        object.hidden_bones = Some(skeleton.list_hidden_bones(&object.bone_visibility));
        object.posed = None;
        is_newly_hidden = true;
      }

      let transforms: Option<Vec<f32>> = match object.mixer.as_mut() {
        Some(mixer) => {
          let skeleton: Option<&Arc<AnimatedSkeleton>> = animations.get(source, &object.visual);

          for WorldHostCycle {
            motion,
            fallback,
            rate,
            play,
            ..
          } in object.cycles.drain(..)
          {
            let Some(clip) = skeleton.and_then(|skeleton| {
              skeleton
                .find_clip(&motion)
                .or_else(|| fallback.and_then(|fallback| skeleton.find_clip(&fallback)))
            }) else {
              continue;
            };
            let last: Option<u64> = object.plays.insert(motion, play);

            if last.is_some_and(|last| last != play) {
              mixer.restart(&clip, rate);
            } else {
              mixer.play(&clip, rate);
            }
          }

          if mixer.is_empty() && object.skeleton.is_settled() && !is_newly_hidden {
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
      let own: &[u32] = object.hidden_bones.as_deref().unwrap_or_default();
      let hidden: Cow<'_, [u32]> = match object.mixer {
        Some(_) => Cow::Borrowed(own),
        None if own.is_empty() => Cow::Borrowed(&pose.hidden_bones),
        None => Cow::Owned(pose.hidden_bones.iter().chain(own).copied().collect()),
      };
      let (current, previous) = object.skeleton.pose(transforms.as_deref(), &hidden);

      updates.push(RenderSceneUpdate::PoseObject {
        handle: *handle,
        current,
        previous,
      });
      is_moved = true;
    }

    is_moved |= self.place_attached(updates, source);

    if is_moved || self.is_segments_stale {
      self.segments = self.collect_segments();
      self.is_segments_stale = false;
    }
  }

  /// Places each attached object where its parent's bone stands this frame, posting those that moved in one batch,
  /// and returns whether any did. One whose parent or bone is not there yet stays where it stands.
  fn place_attached(&mut self, updates: &mut Vec<RenderSceneUpdate>, source: &Arc<dyn WorldLevelSource>) -> bool {
    let Self {
      objects,
      attached,
      animations,
      ..
    } = self;
    let mut moved: Vec<StaticObjectTransform> = Vec::new();

    for (handle, attachment) in attached.iter_mut() {
      let Some(parent) = objects.get(&attachment.parent) else {
        continue;
      };

      if attachment.index.is_none() {
        attachment.index = animations
          .get(source, &parent.visual)
          .and_then(|skeleton| skeleton.find_bone(&attachment.bone));
      }

      let Some(bone) = attachment.index.and_then(|index| parent.skeleton.get_bone(index)) else {
        continue;
      };
      let transform: Mat4 = parent.transform * bone * attachment.offset;

      if attachment.placed == Some(transform) {
        continue;
      }

      moved.push(StaticObjectTransform {
        handle: *handle,
        transform,
        is_teleport: attachment.placed.is_none(),
      });
      attachment.placed = Some(transform);

      if let Some(object) = objects.get_mut(handle) {
        object.transform = transform;
      }
    }

    let is_moved: bool = !moved.is_empty();

    if is_moved {
      updates.push(RenderSceneUpdate::UpdateTransforms(moved));
    }

    is_moved
  }

  /// Where the bone named `bone` of an object stands this frame in its object's space: renderer space for a world
  /// object, eye space for a first-person one. None for an object that is not skinned, while its skeleton is read, or
  /// without such a bone.
  pub(crate) fn find_bone(
    &mut self,
    object: ProxyHandle<StaticObjectProxy>,
    bone: &str,
    source: &Arc<dyn WorldLevelSource>,
  ) -> Option<Mat4> {
    let skinned: &SkinnedObject = self.objects.get(&object)?;
    let index: usize = self.animations.get(source, &skinned.visual)?.find_bone(bone)?;

    Some(skinned.transform * skinned.skeleton.get_bone(index)?)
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
