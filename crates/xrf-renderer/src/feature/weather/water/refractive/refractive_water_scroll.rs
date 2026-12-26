use xrf_math::glam::Vec4;

use crate::feature::weather::water::refractive::water_flow::WaterFlow;
use crate::scene::level::level_time::LevelTime;

/// Offsets that `shaders/static/water_refractive.wgsl` adds to the refractive water's map reads this frame.
///
/// They are computed in `f64` and wrapped to each map's repeat, so the maps scroll as smoothly after a day as in the
/// first minute. The waves' scroll is turned and tiled per layer, so each layer has its own offset.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RefractiveWaterScroll {
  /// Two scrolls of the heights: the first in `xy`, the second, read backwards, in `zw`.
  pub heights: Vec4,
  /// Offsets of the four wave layers, two layers a vector.
  pub wave_layers: [Vec4; 2],
  /// Offsets of the rain ripples' three reads, then of the wind layer.
  pub map_offsets: [Vec4; 2],
  /// Two scrolls of the caustics along `x`, the second read backwards, then the drift of the calm patches.
  pub flow_scrolls: Vec4,
  /// Clocks of the three layers of rain ripples, each from zero to one; `w` is unused.
  pub ripple_clocks: Vec4,
}

impl RefractiveWaterScroll {
  /// Cosines and sines of the wave layers' turns, then their tiling: the shader's `WAVE_TURN_COS`, `WAVE_TURN_SIN` and
  /// `WAVE_TILES`.
  pub(crate) const WAVE_TURN_COS: [f32; 4] = [1.0, 0.484810, -0.731354, -0.731354];
  pub(crate) const WAVE_TURN_SIN: [f32; 4] = [0.0, 0.874620, 0.681998, -0.681998];
  pub(crate) const WAVE_TILES: [f32; 4] = [1.0, std::f32::consts::GOLDEN_RATIO, 0.618034, 0.381966];
  /// Tiling of the wind layer over the waves' coordinates, of the rain ripples' map, and of its second and third reads:
  /// the shader's `GUST_SCALE`, `RIPPLE_MAP_SCALE` and `RIPPLE_LAYER_SCALES`.
  pub(crate) const GUST_SCALE: f32 = 0.1;
  pub(crate) const RIPPLE_MAP_SCALE: f32 = 0.6;
  pub(crate) const RIPPLE_LAYER_SCALES: [f32; 2] = [0.61, 0.87];

  /// Scroll of the waves across and down for each second of `WaterFlow::waves`, then the map repeats that a layer tiled
  /// once runs along its axis in such a second.
  const WAVE_SCROLL: [f64; 2] = [0.065, 0.445];
  const WAVE_PACE: f64 = 0.3;
  /// Two scrolls of the heights for each second of `WaterFlow::heights`.
  const HEIGHT_SCROLLS: [f64; 4] = [0.065, 0.445, 0.105, 0.241];
  /// Two scrolls of the caustics and the drift of the calm patches for each second of `WaterFlow::seconds`.
  const FLOW_SCROLLS: [f64; 4] = [0.1, 0.07, 0.0021, 0.0013];
  /// Cycles of the three layers of rain ripples for each second of `WaterFlow::ripples`.
  const RIPPLE_SPEEDS: [f64; 3] = [1.05, 1.31, 1.58];

  /// Computes the offsets from the sums of `flow`. With parallax (`is_marched`) the waves do not scroll, as the march
  /// sets their coordinates.
  pub(crate) fn new(flow: &WaterFlow, is_marched: bool) -> Self {
    let wrap = |value: f64| LevelTime::wrap(value, 1.0);
    let scroll: [f64; 2] = if is_marched {
      [0.0; 2]
    } else {
      Self::WAVE_SCROLL.map(|rate| flow.waves * rate)
    };
    let layer = |index: usize| -> [f32; 2] {
      let cos: f64 = f64::from(Self::WAVE_TURN_COS[index]);
      let sin: f64 = f64::from(Self::WAVE_TURN_SIN[index]);
      let tile: f64 = f64::from(Self::WAVE_TILES[index]);
      // A deep-water wave's speed grows with the root of its length, so by `1 / sqrt(tile)`. Counted in the layer's own
      // repeats rather than over the surface, that is `tile` times more.
      let run: f64 = flow.waves * Self::WAVE_PACE * tile.sqrt();

      [
        wrap((cos * scroll[0] - sin * scroll[1]) * tile + run),
        wrap((sin * scroll[0] + cos * scroll[1]) * tile),
      ]
    };
    let scrolled = |scale: f64| scroll.map(|it| wrap(it * scale));
    let ripple_scale: f64 = f64::from(Self::RIPPLE_MAP_SCALE);
    let [second_scale, third_scale] = Self::RIPPLE_LAYER_SCALES.map(f64::from);
    let gust_scale: f64 = f64::from(Self::GUST_SCALE);
    let (first, second, third) = (
      scrolled(ripple_scale),
      scrolled(ripple_scale * second_scale),
      scrolled(ripple_scale * third_scale),
    );
    let gust: [f32; 2] = [0, 1].map(|axis| wrap((scroll[axis] + flow.gusts[axis]) * gust_scale));
    let [ripple_1, ripple_2, ripple_3] = Self::RIPPLE_SPEEDS.map(|speed| wrap(flow.ripples * speed));
    let [layer_0, layer_1, layer_2, layer_3] = [0, 1, 2, 3].map(layer);

    Self {
      heights: Vec4::from_array(Self::HEIGHT_SCROLLS.map(|rate| wrap(flow.heights * rate))),
      wave_layers: [
        Vec4::new(layer_0[0], layer_0[1], layer_1[0], layer_1[1]),
        Vec4::new(layer_2[0], layer_2[1], layer_3[0], layer_3[1]),
      ],
      map_offsets: [
        Vec4::new(first[0], first[1], second[0], second[1]),
        Vec4::new(third[0], third[1], gust[0], gust[1]),
      ],
      flow_scrolls: Vec4::from_array(Self::FLOW_SCROLLS.map(|rate| wrap(flow.seconds * rate))),
      ripple_clocks: Vec4::new(ripple_1, ripple_2, ripple_3, 0.0),
    }
  }
}
