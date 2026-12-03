use crate::feature::weather::water::reflection::water_reflection_trace::WaterReflectionTrace;
use crate::feature::weather::water::refractive::refractive_water_scroll::RefractiveWaterScroll;
use crate::lighting::wind::render_wind::RenderWind;

/// What the refractive water plays with this frame besides its settings: the weather's wind and rain, where its map
/// reads have scrolled to, and its reflection.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RefractiveWaterFrame {
  pub wind: RenderWind,
  /// How hard it rains on it.
  pub rain: f32,
  pub scroll: RefractiveWaterScroll,
  /// Whether its reflection draws this frame, and whether its history holds a frame.
  pub is_reflected: bool,
  pub has_history: bool,
  pub trace: WaterReflectionTrace,
}
