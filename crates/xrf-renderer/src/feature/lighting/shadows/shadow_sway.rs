use crate::feature::scene::wind::wind_feature::WindFeature;
use crate::scene::level::level_time::LevelTime;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::static_scene::StaticScene;

/// Share of the interval a frame may come early by and still redraw the sway, so a 60 Hz display just short of the
/// interval does not halve the rate.
const SWAY_SLACK: f32 = 0.1;

/// Texels a lean must cross before a map shows it.
const SWAY_TEXELS: f32 = 0.5;

/// Sway of the trees this frame, as the shadows see it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShadowSway<'a> {
  /// Wind amplitude, which times a tree's reach gives its lean; zero while the trees stand still.
  pub amplitude: f32,
  /// Farthest reach of any tree in metres, weighted by its rigidity.
  pub reach: f32,
  /// Level time now, which a map's wait since its last draw is measured to.
  pub time: LevelTime,
  /// Every place that sways.
  pub places: &'a [StaticSwayingPlace],
}

impl<'a> ShadowSway<'a> {
  /// Seconds between draws of a shadow for the sway alone; the sway is slow, and each draw costs a cull and a draw of
  /// the trees.
  pub(crate) const INTERVAL: f32 = 1.0 / 60.0;

  /// Creates this frame's sway from the `wind` and the swaying places of `scene`, at level time `time`.
  pub(crate) fn of(scene: &'a StaticScene, wind: &WindFeature, time: LevelTime) -> Self {
    Self {
      amplitude: wind.get_sway_amplitude(),
      reach: scene.get_sway_reach(),
      time,
      places: scene.list_swaying(),
    }
  }

  /// Returns whether a map drawn at `drawn_at` is drawn again for the sway alone.
  ///
  /// Its interval must have passed, and a tree reaching `reach` must lean across enough of a texel `texel` wide to
  /// show. Both are in metres, or both per metre of distance from a light.
  pub(crate) fn is_redrawn(&self, reach: f32, texel: f32, drawn_at: LevelTime) -> bool {
    self.is_redrawn_every(reach, texel, drawn_at, Self::INTERVAL)
  }

  /// Returns the same as `is_redrawn`, for an `interval` in seconds.
  pub(crate) fn is_redrawn_every(&self, reach: f32, texel: f32, drawn_at: LevelTime, interval: f32) -> bool {
    self.amplitude * reach > texel * SWAY_TEXELS
      && self
        .get_waited(drawn_at)
        .is_none_or(|waited| waited >= interval * (1.0 - SWAY_SLACK))
  }

  /// Returns how many of `slices` a sweep started at `started` should have drawn by now, at one sweep per `interval`
  /// seconds.
  ///
  /// The first is due at the start. All are due when the start lies ahead of the clock, so a sweep from an earlier time
  /// finishes.
  pub(crate) fn get_swept(&self, started: LevelTime, interval: f32, slices: u32) -> u32 {
    let Some(waited) = self.get_waited(started) else {
      return slices;
    };
    let due: f32 = (waited / interval.max(f32::EPSILON) * slices as f32).ceil();

    due.clamp(1.0, slices as f32) as u32
  }

  /// Returns the start of the sweep after one started at `last`, with sweeps `interval` seconds apart.
  ///
  /// It is an interval after `last` when that is at most an interval ago, so a sweep that waited for its turn keeps its
  /// rate; otherwise it is now.
  pub(crate) fn get_sweep_start(&self, last: LevelTime, interval: f32) -> LevelTime {
    let due: LevelTime = last.get_after(interval);

    if due <= self.time && self.time.get_since(due) < interval {
      due
    } else {
      self.time
    }
  }

  /// Returns the seconds since `drawn_at`, or `None` when it lies ahead of the clock, as after a jump to an earlier
  /// time, which makes the map due.
  fn get_waited(&self, drawn_at: LevelTime) -> Option<f32> {
    (drawn_at <= self.time).then(|| self.time.get_since(drawn_at))
  }
}
