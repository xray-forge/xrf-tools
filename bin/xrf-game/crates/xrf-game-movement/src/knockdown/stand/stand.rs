use xrf_math::glam::Vec3;

use crate::knockdown::stand::get_up::GetUp;
use crate::mode::walk_stance::WalkStance;

/// Place, stance and way in which a creature gets up.
pub(crate) struct Stand {
  pub(crate) get_up: GetUp,
  pub(crate) feet: Vec3,
  /// Node of the AI map under the feet; `None` off the map.
  pub(crate) level_vertex: Option<u32>,
  pub(crate) stance: WalkStance,
}
