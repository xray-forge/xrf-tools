use crate::contract::level::world_model_pose::WorldModelPose;

/// Scene pose last applied to an object.
pub(crate) struct StoodPose {
  pub pose: WorldModelPose,
  /// Whether the pose's motion was available, with the skeleton read.
  pub is_motion_found: bool,
}
