use crate::feature::scene::wind::wind_feature::WindFeature;
use crate::scene::level::level_time::LevelTime;
use crate::scene::static_scene::item::static_swaying_place::StaticSwayingPlace;
use crate::scene::static_scene::static_scene::StaticScene;

/// What of the interval a frame may come early by and still draw for the sway, so a 60 Hz display a hair short of an
/// interval does not halve the sway to every other frame.
const SWAY_SLACK: f32 = 0.1;

/// Texels a lean must cross before a map shows it.
const SWAY_TEXELS: f32 = 0.5;

/// How the trees sway this frame, as the shadows see it: how far they lean, and where they stand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShadowSway<'a> {
  /// The wind's amplitude, which a tree's reach is multiplied by to give how far it leans; zero while trees stand
  /// still.
  pub amplitude: f32,
  /// The farthest any tree reaches, in metres, weighted by its rigidity.
  pub reach: f32,
  /// Level time that a map's wait since its last draw is measured against.
  pub time: LevelTime,
  /// Every place that sways.
  pub places: &'a [StaticSwayingPlace],
}

impl<'a> ShadowSway<'a> {
  /// Seconds between a shadow's draws for what sways alone, at most sixty a second: the sway is slow, and each draw
  /// over the trees costs a light face's or a cascade's cull and draw.
  pub(crate) const INTERVAL: f32 = 1.0 / 60.0;

  /// This frame's sway from the `wind` and the swaying places of `scene`, at level time `time`.
  pub(crate) fn of(scene: &'a StaticScene, wind: &WindFeature, time: LevelTime) -> Self {
    Self {
      amplitude: wind.get_sway_amplitude(),
      reach: scene.get_sway_reach(),
      time,
      places: scene.list_swaying(),
    }
  }

  /// Whether a map drawn at `drawn_at` draws again for the sway alone: once its interval passed, and only where a tree
  /// reaching `reach` leans across enough of a texel `texel` wide to show. Both are metres, or both are per metre of
  /// distance from a light.
  pub(crate) fn is_redrawn(&self, reach: f32, texel: f32, drawn_at: LevelTime) -> bool {
    self.is_redrawn_every(reach, texel, drawn_at, Self::INTERVAL)
  }

  /// `is_redrawn` with an interval of its own, `interval` seconds.
  pub(crate) fn is_redrawn_every(&self, reach: f32, texel: f32, drawn_at: LevelTime, interval: f32) -> bool {
    self.amplitude * reach > texel * SWAY_TEXELS
      && self
        .get_waited(drawn_at)
        .is_none_or(|waited| waited >= interval * (1.0 - SWAY_SLACK))
  }

  /// The slices of a sweep started at `started` due by now, of `slices` swept once each `interval` seconds: the first
  /// at its start, the rest as the time since reaches their share of the interval; all where it started ahead of the
  /// clock, so a sweep from an earlier time finishes.
  pub(crate) fn get_swept(&self, started: LevelTime, interval: f32, slices: u32) -> u32 {
    let Some(waited) = self.get_waited(started) else {
      return slices;
    };
    let due: f32 = (waited / interval.max(f32::EPSILON) * slices as f32).ceil();

    due.clamp(1.0, slices as f32) as u32
  }

  /// When a sweep following one started at `last` starts, sweeps `interval` seconds apart: on their cadence, an
  /// interval after `last`, where that is now or less than an interval ago, so a sweep that waited for its cascade's
  /// turn loses none of its rate; else now.
  pub(crate) fn get_sweep_start(&self, last: LevelTime, interval: f32) -> LevelTime {
    let due: LevelTime = last.get_after(interval);

    if due <= self.time && self.time.get_since(due) < interval {
      due
    } else {
      self.time
    }
  }

  /// Seconds since `drawn_at`; none where it lies ahead of the clock, as after a sequence from an earlier time, which
  /// makes such a map due.
  fn get_waited(&self, drawn_at: LevelTime) -> Option<f32> {
    (drawn_at <= self.time).then(|| self.time.get_since(drawn_at))
  }
}
