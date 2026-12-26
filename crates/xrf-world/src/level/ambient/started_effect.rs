use xrf_math::glam::Vec3;

/// Ambient effect that just started: its section, and its position in engine space, where its sound plays.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StartedEffect {
  pub name: String,
  pub position: Vec3,
}
