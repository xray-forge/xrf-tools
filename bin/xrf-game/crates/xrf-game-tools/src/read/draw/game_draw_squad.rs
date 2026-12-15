use xrf_math::glam::Vec3;

/// Squad on the shown level: record position, whether any member is online, and its assigned smart terrain's position
/// on this level, if any.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameDrawSquad {
  pub position: Vec3,
  pub is_online: bool,
  pub smart: Option<Vec3>,
}
