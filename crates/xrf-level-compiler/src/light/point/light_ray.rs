use xrf_geometry::Ray;

use crate::light::point::light_term::LightTerm;

/// The shadow ray one light asks of one point, and the term its result goes into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightRay {
  pub(crate) ray: Ray,
  /// What the light gives the point by what the ray lets through, its ray number unset.
  pub(crate) term: LightTerm,
}
