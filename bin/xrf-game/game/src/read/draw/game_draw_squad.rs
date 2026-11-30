use xrf_math::glam::Vec3;

/// One squad on the shown level as the drawing reads it: where its record stands, whether any member is online, and
/// where the smart terrain it is assigned to stands, none for one assigned to none on this level.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameDrawSquad {
  pub position: Vec3,
  pub is_online: bool,
  pub smart: Option<Vec3>,
}
