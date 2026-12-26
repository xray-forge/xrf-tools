use xrf_math::glam::Vec3;

/// A-Life switch distances around the actor's record, and the objects on the shown level that switch by them.
///
/// Distances are measured from the record, not from the camera.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameDrawSwitch {
  pub(crate) actor: Vec3,
  pub(crate) online_distance: f32,
  pub(crate) offline_distance: f32,
  pub(crate) online: Vec<Vec3>,
  pub(crate) offline: Vec<Vec3>,
}
