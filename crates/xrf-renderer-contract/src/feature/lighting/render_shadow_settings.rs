use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::feature::lighting::render_contact_shadow_settings::RenderContactShadowSettings;

/// Most cascades of the sun's shadow; the shader keeps their texel sizes in one `vec4`.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAX_SHADOW_CASCADES: usize = 4;

/// Largest reach of the sun's shadow filter in texels each way, the widest there is a pipeline for.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const RENDER_MAX_SHADOW_FILTER: u32 = 3;

/// Smallest width of a cascade in metres, whatever the settings ask; a width of zero would give texels of size zero.
pub(crate) const RENDER_MIN_SHADOW_CASCADE_WIDTH: f32 = 1.0;

/// Largest width of a cascade in metres, whatever the settings ask.
pub(crate) const RENDER_MAX_SHADOW_CASCADE_WIDTH: f32 = 10_000.0;

/// Settings of the sun's shadow: cascades of maps, each a square of the level seen from the sun.
///
/// The engine draws three cascades, 20, 40 and 160 metres wide, at 2048 texels (`render_phase_sun.cpp`,
/// `r2_smap_size`).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderShadowSettings {
  /// Whether the sun casts shadows, which its light shafts and contact shadows need.
  pub is_enabled: bool,
  /// Width of each cascade in metres, nearest first; one to four cascades.
  #[setting(list, min = 1, max = 2000, least = 1, most = RENDER_MAX_SHADOW_CASCADES)]
  pub cascades: Vec<f32>,
  /// Width and height of each cascade's map, in texels.
  #[setting(min = 256, max = 8192, recommended = [1024, 4096])]
  pub resolution: u32,
  /// Reach of the shadow filter in texels each way: 0 compares the four around the point, 1 a 3 by 3 square.
  #[setting(min = 0, max = RENDER_MAX_SHADOW_FILTER)]
  pub filter: u32,
  /// Offset of a point along its normal before it is compared, in texels of its cascade; it prevents self-shadowing.
  #[setting(min = 0, max = 5)]
  pub bias: f32,
  /// Width of the band at a cascade's edge that blends into the next one, as a share of the cascade's width.
  #[setting(min = 0, max = 0.4)]
  pub blend: f32,
  /// Whether the farther cascades are redrawn on fewer frames, at most every 2nd, 4th and 8th for the second to the
  /// fourth.
  ///
  /// Their swaying trees are then also redrawn in larger parts on frames of their own, and the grass's shadows skip the
  /// frames that still leave them redrawn 60 times a second.
  pub is_staggered: bool,
  /// Most redraws of each cascade's swaying trees a second, nearest first; the last value also covers any cascade after
  /// it.
  ///
  /// A lower rate costs less, but the trees' shadows move in visible steps. Each redraw is spread over the frames of
  /// its interval.
  #[setting(list, min = 15, max = 60, least = 1, most = RENDER_MAX_SHADOW_CASCADES)]
  pub sway_rates: Vec<f32>,
  /// Number of nearest cascades whose trees keep swaying; the farther ones keep the trees as last drawn.
  #[setting(min = 0, max = RENDER_MAX_SHADOW_CASCADES)]
  pub sway_cascades: u32,
  /// Most redraws of a cascade a second for the turning sun alone.
  ///
  /// The sun redraws a cascade once its longest shadow has moved half a texel, which under a low sun is many times a
  /// second. A lower rate costs less then, but shadows creep in larger steps.
  #[setting(min = 10, max = 120)]
  pub sun_rate: f32,
  /// Contact shadows; the sun's are drawn only while its cascades are, the local lights' always.
  pub contact: RenderContactShadowSettings,
}

impl Default for RenderShadowSettings {
  /// Returns the engine's three cascades and a fourth three times as wide, with a filter of two texels.
  ///
  /// With a filter of one texel, swaying grass shimmered in the nearest cascades.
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
      sun_rate: 30.0,
      contact: RenderContactShadowSettings::default(),
    }
  }
}

impl RenderShadowSettings {
  /// Most redraws of a cascade's swaying trees a second, whatever the settings ask.
  pub const SWAY_RATE_MOST: f32 = 60.0;

  /// Most redraws of a cascade a second for the turning sun, whatever the settings ask.
  pub const SUN_RATE_MOST: f32 = 120.0;

  /// Returns whether the trees of cascade `index` are redrawn as they sway.
  pub fn is_swaying(&self, index: usize) -> bool {
    index < self.sway_cascades as usize
  }

  /// Returns the seconds between redraws of cascade `index` for swaying trees alone.
  ///
  /// A cascade past the list takes the last rate. The rate is held to 1 to `SWAY_RATE_MOST` a second, and is
  /// `SWAY_RATE_MOST` when it is missing or NaN.
  pub fn get_sway_interval(&self, index: usize) -> f32 {
    let rate: f32 = match self.sway_rates.get(index).or(self.sway_rates.last()) {
      Some(rate) if !rate.is_nan() => rate.clamp(1.0, Self::SWAY_RATE_MOST),
      _ => Self::SWAY_RATE_MOST,
    };

    1.0 / rate
  }

  /// Returns the least seconds between redraws of a cascade for the turning sun alone.
  ///
  /// The rate is held to 1 to `SUN_RATE_MOST` a second, and is `SUN_RATE_MOST` when it is NaN.
  pub fn get_sun_interval(&self) -> f32 {
    let rate: f32 = if self.sun_rate.is_nan() {
      Self::SUN_RATE_MOST
    } else {
      self.sun_rate.clamp(1.0, Self::SUN_RATE_MOST)
    };

    1.0 / rate
  }

  /// Returns the number of cascades drawn, at most four, or 0 while shadows are off.
  pub fn get_cascade_count(&self) -> usize {
    if self.is_enabled {
      self.cascades.len().min(RENDER_MAX_SHADOW_CASCADES)
    } else {
      0
    }
  }

  /// Returns the width of cascade `index` in metres.
  ///
  /// It is held between `RENDER_MIN_SHADOW_CASCADE_WIDTH` and `RENDER_MAX_SHADOW_CASCADE_WIDTH`, and is the least when
  /// missing or NaN.
  pub fn get_cascade_width(&self, index: usize) -> f32 {
    match self.cascades.get(index) {
      Some(width) if !width.is_nan() => width.clamp(RENDER_MIN_SHADOW_CASCADE_WIDTH, RENDER_MAX_SHADOW_CASCADE_WIDTH),
      _ => RENDER_MIN_SHADOW_CASCADE_WIDTH,
    }
  }

  /// Returns the width in metres of the last of the `cascades` nearest cascades, or `None` when none is drawn.
  pub fn get_reach(&self, cascades: u32) -> Option<f32> {
    let count: usize = self.get_cascade_count().min(cascades as usize);

    count.checked_sub(1).map(|last| self.get_cascade_width(last))
  }

  /// Returns the filter's reach in texels each way, at most `RENDER_MAX_SHADOW_FILTER`.
  pub fn get_filter(&self) -> u32 {
    self.filter.min(RENDER_MAX_SHADOW_FILTER)
  }

  /// Returns whether the sun's contact shadows are drawn, which needs its cascades.
  pub fn is_sun_contact_drawn(&self) -> bool {
    self.is_enabled && self.contact.is_drawn()
  }
}
