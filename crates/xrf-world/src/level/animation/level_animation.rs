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
use crate::level::animation::model_animations::ModelAnimations;
use crate::level::animation::skin_rows::SkinRows;
use crate::level::animation::skinned_object::SkinnedObject;

/// The skinned objects standing in a level's scene and how they are posed: each one's skeleton and place, and either
/// the cycles its host plays on it, mixed every frame, or the pose asked of the scene, which an object posts only until
/// it stands as asked. Objects hanging from a bone of one follow it.
pub(crate) struct LevelAnimation {
  objects: HashMap<ProxyHandle<RenderObject>, SkinnedObject>,
  /// Objects hanging from a skinned object's bone, by their own handle.
  attached: HashMap<ProxyHandle<RenderObject>, AttachedObject>,
  animations: ModelAnimations,
  pose: WorldModelPose,
  /// Whether a viewport draws the objects' skeletons, which alone need the segments.
  is_skeleton_drawn: bool,
  /// Every object's bones as segments in renderer space, made again only when one moves, comes or goes; none while
  /// no skeleton is drawn.
  segments: Arc<[(Vec3, Vec3)]>,
  /// Buffer the segments are collected in, kept between frames so collecting stops growing it.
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

  /// How many skeletons its objects asked for are still being read, each object standing in its bind pose meanwhile.
  pub(crate) fn count_pending_skeletons(&self) -> u32 {
    self.animations.count_pending()
  }

  /// Starts reading the skeleton skinned visual `visual` plays its motions on, ahead of any object of it posing; each
  /// frame takes it in once read ([`Self::take_skeletons`]), so it counts as read whether or not an object poses on it.
  pub(crate) fn preload_skeleton(&mut self, source: &Arc<dyn WorldLevelSource>, visual: &str) {
    self.animations.get(source, visual);
  }

  /// Takes in the skeletons read since the last frame.
  pub(crate) fn take_skeletons(&mut self) {
    self.animations.take_read();
  }

  /// Stands every skinned object its host does not animate as asked from the next frame on.
  pub(crate) fn set_pose(&mut self, pose: &WorldModelPose) {
    if self.pose != *pose {
      self.pose = pose.clone();
    }
  }

  /// Collects the objects' segments from the next `pose` on where `is_drawn`, though nothing moves by then, or none.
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

  /// Poses an object newly standing in the scene.
  pub(crate) fn add(&mut self, object: ProxyHandle<RenderObject>, skinned: SkinnedObject) {
    self.objects.insert(object, skinned);
    self.is_segments_stale = true;
  }

  pub(crate) fn remove(&mut self, object: ProxyHandle<RenderObject>) {
    self.is_segments_stale |= self.objects.remove(&object).is_some();
    self.attached.remove(&object);
  }

  /// Hangs an object standing in the scene from the bone of `parent` its attachment names, `offset` from it, placing it
  /// there from this frame on, its own root held at its place where the attachment locks it; asked again, only the
  /// offset changes unless the bone or parent does.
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

  /// Moves an object's bones along with it to where `transform` stands it.
  pub(crate) fn place(&mut self, object: ProxyHandle<RenderObject>, transform: Mat4) {
    if let Some(skinned) = self.objects.get_mut(&object) {
      skinned.transform = transform;
      self.is_segments_stale = true;
    }
  }

  /// Plays a cycle on an animated object from this frame as its host names it, from its start when its `play` differs
  /// from the start it last played under; ignored for one its host does not animate.
  pub(crate) fn cue(&mut self, object: ProxyHandle<RenderObject>, cycle: WorldHostCycle) {
    if let Some(skinned) = self.objects.get_mut(&object).filter(|skinned| skinned.mixer.is_some()) {
      skinned.cycles.push(cycle);
    }
  }

  /// Stands an animated object by `bones` this frame, in its own space, whatever it plays; ignored for one its host
  /// does not animate.
  pub(crate) fn stand(&mut self, object: ProxyHandle<RenderObject>, bones: Arc<[Mat4]>) {
    if let Some(skinned) = self.objects.get_mut(&object).filter(|skinned| skinned.mixer.is_some()) {
      skinned.given = Some(bones);
    }
  }

  /// Posts the bone matrices of each skinned object whose pose changes this frame, `step` after the last, and the last
  /// frame's beside them: an animated one's cycles played on and mixed, or the bones its host stands, else one where
  /// the scene's pose or its motion's arrival changed, or one new or still settling, until it stands as asked. A
  /// skeleton or motion still on its way poses the bind pose meanwhile. The bones its host hides collapse from the
  /// frame its skeleton is read, an object the scene poses hiding the scene's as well.
  pub(crate) fn pose(
    &mut self,
    updates: &mut Vec<RenderSceneUpdate>,
    source: &Arc<dyn WorldLevelSource>,
    step: Duration,
  ) {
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
    object: ProxyHandle<RenderObject>,
    bone: &str,
    source: &Arc<dyn WorldLevelSource>,
  ) -> Option<Mat4> {
    let skinned: &SkinnedObject = self.objects.get(&object)?;
    let index: usize = self.animations.get(source, &skinned.visual)?.find_bone(bone)?;

    Some(skinned.transform * skinned.skeleton.get_bone(index)?)
  }

  /// Every skinned object's bones as segments in renderer space, child then parent, where this frame poses them; none
  /// while no skeleton is drawn.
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
