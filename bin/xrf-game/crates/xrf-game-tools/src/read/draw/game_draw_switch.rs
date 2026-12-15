use xrf_math::glam::Vec3;

/// A-Life switch as drawn: the actor record's position (distances are weighed from it whatever the camera), online and
/// offline distances, and positions of switching objects on the shown level.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameDrawSwitch {
  pub(crate) actor: Vec3,
  pub(crate) online_distance: f32,
  pub(crate) offline_distance: f32,
  pub(crate) online: Vec<Vec3>,
  pub(crate) offline: Vec<Vec3>,
}
