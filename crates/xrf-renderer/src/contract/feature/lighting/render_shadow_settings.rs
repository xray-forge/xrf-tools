use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

use crate::contract::feature::lighting::render_contact_shadow_settings::RenderContactShadowSettings;

/// Cascades the sun's shadow can be cut into at most: the sun reads their texels from one `vec4`.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const RENDER_MAX_SHADOW_CASCADES: usize = 4;

/// Texels the sun's shadow filter reaches each way at most: the widest the sun's pass has a pipeline for.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAX_SHADOW_FILTER: u32 = 3;

/// Metres a cascade is across at least, whatever a setting asks: a width of nought would cut it into texels of nought.
pub(crate) const RENDER_MIN_SHADOW_CASCADE_WIDTH: f32 = 1.0;

/// Metres a cascade is across at most, whatever a setting asks.
pub(crate) const RENDER_MAX_SHADOW_CASCADE_WIDTH: f32 = 10_000.0;

/// The sun's shadow: cascades of maps, each a square of the level seen from the sun, drawn through the static draws
/// and sampled by the sun's light. The engine's are three, 20, 40 and 160 metres across, at 2048 texels
/// (`render_phase_sun.cpp`, `r2_smap_size`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderShadowSettings {
  pub is_enabled: bool,
  /// Each cascade's width in metres, nearest first; as many cascades as widths, at most four.
  #[setting(list,min = 1, max = 2000, most = RENDER_MAX_SHADOW_CASCADES)]
  pub cascades: Vec<f32>,
  /// Texels each cascade's map is across.
  #[setting(min = 256, max = 8192, recommended = [1024, 4096])]
  pub resolution: u32,
  /// Filter reach in texels each way: zero for the four around the point, one for a 3x3.
  #[setting(min = 0, max = RENDER_MAX_SHADOW_FILTER)]
  pub filter: u32,
  /// How far a point is moved along its normal before it is compared, in texels of its cascade.
  #[setting(min = 0, max = 5)]
  pub bias: f32,
  /// How far in from a cascade's edge, as a share of its width, the next cascade is mixed in.
  // Kept short of the map's middle, where every point would blend.
  #[setting(min = 0, max = 0.4)]
  pub blend: f32,
  /// Whether cascade `n` is drawn at most every `2^n` frames, the far ones sharing frames the near one does not, and
  /// the farther cascades' sway sweeps drawn on frames of their own, in larger runs, rather than every frame.
  pub is_staggered: bool,
  /// Times a second each cascade redraws its swaying trees at most, nearest first, one past the list taking the last:
  /// fewer to redraw them less, their shadows then stepping between the sway's poses. A redraw is spread over the
  /// frames of its interval, a run of rows on each of the cascade's turns.
  #[setting(list,min = 15, max = 60, most = RENDER_MAX_SHADOW_CASCADES)]
  pub sway_rates: Vec<f32>,
  /// How many of the nearest cascades redraw their trees as they sway: all four by default, fewer to keep the farther
  /// ones' trees as they were last drawn, as engines stop animating distant foliage's shadows.
  #[setting(min = 0, max = RENDER_MAX_SHADOW_CASCADES)]
  pub sway_cascades: u32,
  /// The contact shadows: the sun's under the cascades, drawn only while the cascades are, and the local lights',
  /// drawn whether the cascades are or not.
  pub contact: RenderContactShadowSettings,
}

impl Default for RenderShadowSettings {
  /// The engine's three cascades and a fourth reaching three times as far, with a filter two texels wide: a texel wide,
  /// the grass's blades shimmered in the nearest cascades as they swayed across its texels.
  fn default() -> Self {
    Self {
      is_enabled: true,
      cascades: vec![20.0, 40.0, 160.0, 480.0],
      resolution: 2048,
      filter: 2,
      bias: 1.5,
      blend: 0.25,
      is_staggered: true,
      sway_rates: vec![30.0, 30.0, 15.0, 15.0],
      sway_cascades: RENDER_MAX_SHADOW_CASCADES as u32,
      contact: RenderContactShadowSettings::default(),
    }
  }
}

impl RenderShadowSettings {
  /// Times a second a cascade redraws its swaying trees at most, whatever a setting asks.
  pub const SWAY_RATE_MOST: f32 = 60.0;

  /// Whether cascade `index` redraws its trees as they sway.
  pub fn is_swaying(&self, index: usize) -> bool {
    index < self.sway_cascades as usize
  }

  /// Seconds between cascade `index`'s redraws for the sway alone: its rate's, or the last rate's past the list, at
  /// most `SWAY_RATE_MOST` a second; that many for none or one not a number.
  pub fn get_sway_interval(&self, index: usize) -> f32 {
    let rate: f32 = match self.sway_rates.get(index).or(self.sway_rates.last()) {
      Some(rate) if !rate.is_nan() => rate.clamp(1.0, Self::SWAY_RATE_MOST),
      _ => Self::SWAY_RATE_MOST,
    };

    1.0 / rate
  }

  /// Cascades drawn: as many as widths, at most four, and none while shadows are off.
  pub fn get_cascade_count(&self) -> usize {
    if self.is_enabled {
      self.cascades.len().min(RENDER_MAX_SHADOW_CASCADES)
    } else {
      0
    }
  }

  /// Cascade `index`'s width in metres, from `RENDER_MIN_SHADOW_CASCADE_WIDTH` to `RENDER_MAX_SHADOW_CASCADE_WIDTH`;
  /// the least for one missing or not a number.
  pub fn get_cascade_width(&self, index: usize) -> f32 {
    match self.cascades.get(index) {
      Some(width) if !width.is_nan() => width.clamp(RENDER_MIN_SHADOW_CASCADE_WIDTH, RENDER_MAX_SHADOW_CASCADE_WIDTH),
      _ => RENDER_MIN_SHADOW_CASCADE_WIDTH,
    }
  }

  /// Metres the `cascades` nearest cascades drawn reach from the eye: the last such cascade's width; none for no
  /// cascade.
  pub fn get_reach(&self, cascades: u32) -> Option<f32> {
    let count: usize = self.get_cascade_count().min(cascades as usize);

    count.checked_sub(1).map(|last| self.get_cascade_width(last))
  }

  /// Texels the filter reaches each way, at most `RENDER_MAX_SHADOW_FILTER`.
  pub fn get_filter(&self) -> u32 {
    self.filter.min(RENDER_MAX_SHADOW_FILTER)
  }

  /// Whether the sun's contact shadows are drawn: only under its cascades.
  pub fn is_sun_contact_drawn(&self) -> bool {
    self.is_enabled && self.contact.is_drawn()
  }
}
