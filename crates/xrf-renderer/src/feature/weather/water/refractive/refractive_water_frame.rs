use xrf_renderer_contract::RenderWind;

use crate::feature::weather::water::reflection::water_reflection_trace::WaterReflectionTrace;
use crate::feature::weather::water::refractive::refractive_water_scroll::RefractiveWaterScroll;

/// Inputs of the refractive water's uniform besides its settings: the weather's wind and rain, the scroll of its maps,
/// and its reflection.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RefractiveWaterFrame {
  pub wind: RenderWind,
  /// Density of the rain.
  pub rain: f32,
  pub scroll: RefractiveWaterScroll,
  /// Whether the reflection is drawn this frame, then whether its history is valid.
  pub is_reflected: bool,
  pub has_history: bool,
  pub trace: WaterReflectionTrace,
}
