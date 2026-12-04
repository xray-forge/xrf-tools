use std::collections::HashMap;
use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer::RenderModelSkeleton;
use xrf_visual::AnimationMixer;

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::level::animation::posed_skeleton::PosedSkeleton;

/// One skinned object standing in a level's scene: its skeleton as posed, where it stands, its visual, and the cycles
/// its host plays on it, or the scene's pose it last stood in.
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
    }
  }
}
