use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderLightState;
use xrf_renderer_scene::{LightBasis, LightKey};

use crate::feature::lighting::lights::asks::light_fades::LightFades;

/// Light a view asks for this frame.
pub struct LightInView {
  /// Metres from the eye to the edge of its bound, which the nearest are kept by.
  pub distance: f32,
  /// Whether the view sees its bound; a light out of view is only kept ready.
  pub is_seen: bool,
  pub key: LightKey,
  pub basis: LightBasis,
  pub bound: Vec4,
  pub fades: LightFades,
  /// How the light is drawn this frame.
  pub state: RenderLightState,
}
