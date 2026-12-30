use std::sync::Arc;
use std::time::Duration;

use xrf_collections::HashMap;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{RenderObject, RenderSceneUpdate, StaticObjectTransform};
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::LoadWorkers;
use xrf_visual::AnimatedSkeleton;

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::object::world_host_attachment::WorldHostAttachment;
use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::animation::attached_object::AttachedObject;
use crate::level::animation::attachment_bone::AttachmentBone;
use crate::level::animation::model_animations::ModelAnimations;
use crate::level::animation::skin_rows::SkinRows;
use crate::level::animation::skinned_object::SkinnedObject;

/// Skinned objects of a level's scene and their poses.
///
/// An object plays the cycles its host names, mixed every frame, or takes the scene's pose and posts only until it
/// settles. Objects attached to a bone follow it.
pub(crate) struct LevelAnimation {
  objects: HashMap<ProxyHandle<RenderObject>, SkinnedObject>,
  /// Objects attached to a skinned object's bone, by their own handle.
  attached: HashMap<ProxyHandle<RenderObject>, AttachedObject>,
  animations: ModelAnimations,
  pose: WorldModelPose,
  /// Whether a viewport draws the skeletons, which alone need the segments.
  is_skeleton_drawn: bool,
  /// Bones of every object as segments in renderer space, rebuilt only when an object moves, arrives or leaves; empty
  /// while no skeleton is drawn.
  segments: Arc<[(Vec3, Vec3)]>,
  /// Buffer the segments are collected in, kept to avoid reallocating.
  collected: Vec<(Vec3, Vec3)>,
  is_segments_stale: bool,
}

impl LevelAnimation {
  pub(crate) fn new(workers: &LoadWorkers) -> Self {
    Self {
      objects: HashMap::new(),
      attached: HashMap::new(),
      animations: ModelAnimations::new(workers),
      pose: WorldModelPose::default(),
      is_skeleton_drawn: false,
      segments: Arc::from([]),
      collected: Vec::new(),
      is_segments_stale: false,
    }
  }

  /// Counts the requested skeletons still being read; their objects stay in the bind pose meanwhile.
  pub(crate) fn count_pending_skeletons(&self) -> u32 {
    self.animations.count_pending()
  }

  /// Starts reading the skeleton of `visual` before any object poses on it; it is taken in once read
  /// ([`Self::take_skeletons`]).
  pub(crate) fn preload_skeleton(&mut self, source: &Arc<dyn WorldLevelSource>, visual: &str) {
    self.animations.get(source, visual);
  }

  /// Returns whether the skeleton of `visual` was read or cannot be, requesting it on the first call.
  pub(crate) fn is_skeleton_settled(&mut self, source: &Arc<dyn WorldLevelSource>, visual: &str) -> bool {
    self.animations.get(source, visual).is_some() || !self.animations.is_pending(visual)
  }

  /// Takes in the skeletons read since the last frame.
  pub(crate) fn take_skeletons(&mut self) {
    self.animations.take_read();
  }

  /// Sets the pose of every skinned object its host does not animate, from the next frame on.
  pub(crate) fn set_pose(&mut self, pose: &WorldModelPose) {
    if self.pose != *pose {
      self.pose = pose.clone();
    }
  }

  /// Sets whether segments are collected, from the next `pose` on even if nothing moves.
  pub(crate) fn set_skeleton_drawn(&mut self, is_drawn: bool) {
    if self.is_skeleton_drawn == is_drawn {
      return;
    }

    self.is_skeleton_drawn = is_drawn;

    if is_drawn {
      self.is_segments_stale = true;
    } else {
      self.segments = Arc::from([]);
      self.collected = Vec::new();
    }
  }

  /// Adds an object newly placed in the scene and poses it.
  pub(crate) fn add(&mut self, object: ProxyHandle<RenderObject>, skinned: SkinnedObject) {
    self.objects.insert(object, skinned);
    self.is_segments_stale = true;
  }

  pub(crate) fn remove(&mut self, object: ProxyHandle<RenderObject>) {
    self.is_segments_stale |= self.objects.remove(&object).is_some();
    self.attached.remove(&object);
  }

  /// Attaches an object to a bone of `parent`, `offset` from it, and places it there from this frame on.
  ///
  /// Its own root stays in place when the attachment locks it. Attaching again to the same bone only changes the
  /// offset.
  pub(crate) fn attach(
    &mut self,
    object: ProxyHandle<RenderObject>,
    parent: ProxyHandle<RenderObject>,
    attachment: &WorldHostAttachment,
    offset: Mat4,
  ) {
    match self.attached.get_mut(&object) {
      Some(attached) if attached.is_same_bone(parent, &attachment.bone) => attached.offset = offset,
      _ => {
        self
          .attached
          .insert(object, AttachedObject::new(parent, &attachment.bone, offset));
      }
    }

    if let Some(mixer) = self.objects.get_mut(&object).and_then(|skinned| skinned.mixer.as_mut()) {
      mixer.set_root_locked(attachment.is_root_locked);
    }
  }

  /// Moves an object and its bones to `transform`.
  pub(crate) fn place(&mut self, object: ProxyHandle<RenderObject>, transform: Mat4) {
    if let Some(skinned) = self.objects.get_mut(&object) {
      skinned.transform = transform;
      self.is_segments_stale = true;
    }
  }

  /// Plays a host's cycle on an animated object from this frame, restarting it when its `play` differs from the last
  /// one.
  ///
  /// Ignored for an object its host does not animate.
  pub(crate) fn cue(&mut self, object: ProxyHandle<RenderObject>, cycle: WorldHostCycle) {
    if let Some(skinned) = self.objects.get_mut(&object).filter(|skinned| skinned.mixer.is_some()) {
      skinned.cycles.push(cycle);
    }
  }

  /// Sets an animated object's bones for this frame, in its own space, in place of its cycles.
  ///
  /// Ignored for an object its host does not animate.
  pub(crate) fn stand(&mut self, object: ProxyHandle<RenderObject>, bones: Arc<[Mat4]>) {
    if let Some(skinned) = self.objects.get_mut(&object).filter(|skinned| skinned.mixer.is_some()) {
      skinned.given = Some(bones);
    }
  }

  /// Posts the bone matrices of every skinned object whose pose changes this frame, beside those of the last frame;
  /// `step` is the time since then.
  ///
  /// An animated object mixes its cycles or takes its host's bones. Any other posts while it is new, unsettled, or when
  /// the scene's pose or motion changes. Objects stay in the bind pose until their skeleton or motion arrives. Bones
  /// the host hides collapse once the skeleton is read, and an object in the scene's pose also hides the scene's bones.
  pub(crate) fn pose(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    source: &Arc<dyn WorldLevelSource>,
    step: Duration,
  ) {
    xrf_profiler::scope!("pose objects");

    self.take_skeletons();

    let Self {
      objects,
      animations,
      pose,
      ..
    } = self;
    let mut is_moved: bool = false;

    for (handle, object) in objects.iter_mut() {
      let skeleton: Option<&Arc<AnimatedSkeleton>> = if object.needs_skeleton(pose) {
        animations.get(source, &object.visual)
      } else {
        None
      };
      let Some(SkinRows { current, previous }) = object.pose(skeleton, pose, step) else {
        continue;
      };

      updates.push(RenderSceneUpdate::PoseObject {
        handle: *handle,
        current,
        previous,
      });
      is_moved = true;
    }

    is_moved |= self.place_attached(updates, source);

    if self.is_skeleton_drawn && (is_moved || self.is_segments_stale) {
      self.collect_segments();
      self.is_segments_stale = false;
    }
  }

  /// Moves each attached object to its parent's bone, posting the moved ones in one batch, and returns whether any
  /// moved.
  ///
  /// One whose parent or bone is missing stays in place.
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

  /// Finds whether `parent` has `bone` for another object to be attached to, requesting its skeleton on the first call.
  pub(crate) fn find_attachment_bone(
    &mut self,
    parent: ProxyHandle<RenderObject>,
    bone: &str,
    source: &Arc<dyn WorldLevelSource>,
  ) -> AttachmentBone {
    let Some(skinned) = self.objects.get(&parent) else {
      return AttachmentBone::Missing;
    };

    let is_found: Option<bool> = self
      .animations
      .get(source, &skinned.visual)
      .map(|skeleton| skeleton.find_bone(bone).is_some());

    match is_found {
      Some(true) => AttachmentBone::Found,
      None if self.animations.is_pending(&skinned.visual) => AttachmentBone::Pending,
      _ => AttachmentBone::Missing,
    }
  }

  /// Finds the transform of an object's bone this frame in its object's space: renderer space for a world object, eye
  /// space for a first-person one.
  ///
  /// Returns `None` for an object that is not skinned, whose skeleton is still being read, or that has no such bone.
  pub(crate) fn find_bone(
    &mut self,
    object: ProxyHandle<RenderObject>,
    bone: &str,
    source: &Arc<dyn WorldLevelSource>,
  ) -> Option<Mat4> {
    let skinned: &SkinnedObject = self.objects.get(&object)?;
    let index: usize = self.animations.get(source, &skinned.visual)?.find_bone(bone)?;

    Some(skinned.transform * skinned.skeleton.get_bone(index)?)
  }

  /// Returns the bones of every skinned object as segments in renderer space, child then parent; empty while no
  /// skeleton is drawn.
  pub(crate) fn list_segments(&self) -> Arc<[(Vec3, Vec3)]> {
    Arc::clone(&self.segments)
  }

  fn collect_segments(&mut self) {
    self.collected.clear();

    for object in self.objects.values() {
      self.collected.extend(object.skeleton.iter_segments(object.transform));
    }

    self.segments = Arc::from(self.collected.as_slice());
  }
}
