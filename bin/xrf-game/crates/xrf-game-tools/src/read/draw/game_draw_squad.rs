use xrf_math::glam::Vec3;

/// Squad on the shown level, with its assigned smart terrain's position when that is on the level too.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameDrawSquad {
  pub(crate) position: Vec3,
  pub(crate) is_online: bool,
  pub(crate) smart: Option<Vec3>,
}
