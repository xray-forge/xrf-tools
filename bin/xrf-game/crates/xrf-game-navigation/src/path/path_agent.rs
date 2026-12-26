use xrf_math::glam::Vec3;

use crate::locomotion::locomotion_settings::LocomotionSettings;

/// Body that follows a path (Detour `dtCrowdAgentParams`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PathAgent<'a> {
  /// Engine-space velocity of the last tick in m/s.
  pub(crate) velocity: Vec3,
  pub(crate) settings: &'a LocomotionSettings,
}
