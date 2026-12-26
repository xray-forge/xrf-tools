use xrf_math::glam::{Vec2, Vec4};

use crate::feature::weather::water::refractive::water_flow::WaterFlow;
use crate::scene::level::level_time::LevelTime;

/// Offsets that `shaders/static/water_refractive.wgsl` adds to the refractive water's map reads this frame.
///
/// They are computed in `f64` and wrapped to each map's repeat, so the maps scroll as smoothly after a day as in the
/// first minute.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RefractiveWaterScroll {
  /// Two scrolls of the heights: the first in `xy`, the second, read backwards, in `zw`.
  pub heights: Vec4,
  /// Offset of each of the four wave layers along its own axis.
  pub wave_runs: Vec4,
  /// Offset of the wind layer.
  pub gust_offset: Vec2,
  /// Two scrolls of the caustics along `x`, the second read backwards, then the drift of the calm patches.
  pub flow_scrolls: Vec4,
  /// Clocks of the three layers of rain ripples, each from zero to one; `w` is unused.
  pub ripple_clocks: Vec4,
}

impl RefractiveWaterScroll {
  /// Tiling of the wave layers: the shader's `WAVE_TILES`.
  pub(crate) const WAVE_TILES: [f32; 4] = [1.0, std::f32::consts::GOLDEN_RATIO, 0.618034, 0.381966];
  /// Tiling of the wind layer over the waves' coordinates: the shader's `GUST_SCALE`.
  pub(crate) const GUST_SCALE: f32 = 0.1;

  /// Map repeats that a wave layer tiled once runs along its axis for each second of `WaterFlow::waves`.
  const WAVE_PACE: f64 = 0.3;
  /// Two scrolls of the heights for each second of `WaterFlow::heights`.
  const HEIGHT_SCROLLS: [f64; 4] = [0.065, 0.445, 0.105, 0.241];
  /// Two scrolls of the caustics and the drift of the calm patches for each second of `WaterFlow::seconds`.
  const FLOW_SCROLLS: [f64; 4] = [0.1, 0.07, 0.0021, 0.0013];
  /// Cycles of the three layers of rain ripples for each second of `WaterFlow::ripples`.
  const RIPPLE_SPEEDS: [f64; 3] = [1.05, 1.31, 1.58];

  /// Computes the offsets from the sums of `flow`.
  pub(crate) fn new(flow: &WaterFlow) -> Self {
    let wrap = |value: f64| LevelTime::wrap(value, 1.0);
    // A deep-water wave's speed grows with the root of its length, so by `1 / sqrt(tile)`. Counted in the layer's own
    // repeats rather than over the surface, that is `tile` times more.
    let wave_run = |tile: f32| wrap(flow.waves * Self::WAVE_PACE * f64::from(tile).sqrt());
    let [ripple_1, ripple_2, ripple_3] = Self::RIPPLE_SPEEDS.map(|speed| wrap(flow.ripples * speed));

    Self {
      heights: Vec4::from_array(Self::HEIGHT_SCROLLS.map(|rate| wrap(flow.heights * rate))),
      wave_runs: Vec4::from_array(Self::WAVE_TILES.map(wave_run)),
      gust_offset: Vec2::from_array(flow.gusts.to_array().map(|it| wrap(it * f64::from(Self::GUST_SCALE)))),
      flow_scrolls: Vec4::from_array(Self::FLOW_SCROLLS.map(|rate| wrap(flow.seconds * rate))),
      ripple_clocks: Vec4::new(ripple_1, ripple_2, ripple_3, 0.0),
    }
  }
}
