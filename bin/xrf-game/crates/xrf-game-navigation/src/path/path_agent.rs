use xrf_math::glam::Vec3;

use crate::locomotion::locomotion_settings::LocomotionSettings;

/// The body a path is followed with (Detour `dtCrowdAgentParams`): how it moves now and how it can.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PathAgent<'a> {
  /// Engine-space velocity it moved at last, in metres a second.
  pub(crate) velocity: Vec3,
  pub(crate) settings: &'a LocomotionSettings,
}
