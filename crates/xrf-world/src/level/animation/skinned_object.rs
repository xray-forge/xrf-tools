use std::collections::HashMap;
use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer::RenderModelSkeleton;
use xrf_visual::{AnimationMixer, BoneVisibility};

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::level::animation::posed_skeleton::PosedSkeleton;

/// One skinned object standing in a level's scene: its skeleton as posed, where it stands, its visual, the cycles its
/// host plays on it, or the scene's pose it last stood in, and the bones its host hides.
pub(crate) struct SkinnedObject {
  pub(crate) skeleton: PosedSkeleton,
  pub(crate) transform: Mat4,
  pub(crate) visual: Arc<str>,
  /// What its host plays on it; `None` for one the scene's pose stands.
  pub(crate) mixer: Option<AnimationMixer>,
  /// Cycles its host named this frame, played once its visual's skeleton is read.
  pub(crate) cycles: Vec<WorldHostCycle>,
  /// The start each motion last played under, which a cycle naming another restarts.
  pub(crate) plays: HashMap<Arc<str>, u64>,
  /// The scene's pose it last stood in, and whether its motion had been found then; none before the first.
  pub(crate) posed: Option<(WorldModelPose, bool)>,
  /// The bones its host shows or hides, in order.
  pub(crate) bone_visibility: Vec<BoneVisibility>,
  /// The bones that leaves hidden, by index; `None` until its visual's skeleton is read to find them.
  pub(crate) hidden_bones: Option<Vec<u32>>,
}

impl SkinnedObject {
  /// An object of `visual` with `skeleton` where `transform` stands it, playing its host's cycles when `mixer` is given,
  /// else standing in the scene's pose.
  pub(crate) fn new(
    skeleton: &RenderModelSkeleton,
    (visual, transform): (&Arc<str>, Mat4),
    mixer: Option<AnimationMixer>,
  ) -> Self {
    Self {
      skeleton: PosedSkeleton::new(skeleton),
      transform,
      visual: Arc::clone(visual),
      mixer,
      cycles: Vec::new(),
      plays: HashMap::new(),
      posed: None,
      bone_visibility: Vec::new(),
      hidden_bones: Some(Vec::new()),
    }
  }

  /// Shows or hides its bones as `bone_visibility` sets them, once its visual's skeleton is read.
  pub(crate) fn with_bone_visibility(mut self, bone_visibility: Vec<BoneVisibility>) -> Self {
    self.hidden_bones = bone_visibility.is_empty().then(Vec::new);
    self.bone_visibility = bone_visibility;
    self
  }
}
