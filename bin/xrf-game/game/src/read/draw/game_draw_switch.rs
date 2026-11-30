use xrf_math::glam::Vec3;

/// A-Life's switch as the drawing reads it: where the actor's record stands, which the distances are weighed from
/// whatever camera the view follows, the online and offline distances, and where the shown level's objects switching
/// by them stand, online and offline.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameDrawSwitch {
  pub actor: Vec3,
  pub online_distance: f32,
  pub offline_distance: f32,
  pub online: Vec<Vec3>,
  pub offline: Vec<Vec3>,
}
