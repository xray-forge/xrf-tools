use crate::contract::level::world_model_pose::WorldModelPose;

/// The scene's pose an object last stood in.
pub(crate) struct StoodPose {
  pub pose: WorldModelPose,
  /// Whether its motion had been found then, its skeleton read.
  pub is_motion_found: bool,
}
