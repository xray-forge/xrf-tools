use xrf_geometry::Ray;

use crate::light::point::light_term::LightTerm;

/// Shadow ray from one point toward one light, with the term its result goes into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LightRay {
  pub(crate) ray: Ray,
  /// Light the point receives by what the ray lets through, with no ray number set.
  pub(crate) term: LightTerm,
}
