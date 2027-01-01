use xrf_math::glam::Vec4;

use crate::feature::lighting::lights::asks::light_fades::LightFades;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::scene::level::lights::light_key::LightKey;

/// Light a view asks for this frame.
pub(crate) struct LightInView {
  /// Metres from the eye to the edge of its bound, which the nearest are kept by.
  pub distance: f32,
  /// Whether the view sees its bound; a light out of view is only kept ready.
  pub is_seen: bool,
  pub key: LightKey,
  pub basis: LightBasis,
  pub bound: Vec4,
  pub fades: LightFades,
  /// Visible share of the light's group; one for a light without a group.
  pub share: f32,
}
