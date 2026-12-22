use xrf_math::glam::Vec3;

use crate::knockdown::stand::get_up::GetUp;
use crate::mode::walk_stance::WalkStance;

/// Where a creature gets up: the way, the ground it stands on and the stance it takes there.
pub(crate) struct Stand {
  pub(crate) get_up: GetUp,
  pub(crate) feet: Vec3,
  /// The AI map's node under it; `None` off the map.
  pub(crate) level_vertex: Option<u32>,
  pub(crate) stance: WalkStance,
}
