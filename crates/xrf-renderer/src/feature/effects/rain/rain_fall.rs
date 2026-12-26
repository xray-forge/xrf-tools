use std::f32::consts::FRAC_PI_2;

use xrf_math::glam::{Vec2, Vec3};

use crate::feature::effects::rain::rain_frame::RainFrame;

/// `drop_max_angle` (the extended engine's `Rain.cpp`): the drops' lean under the strongest wind, 35 degrees.
const MAX_LEAN: f32 = 35.0 * std::f32::consts::PI / 180.0;

/// `drop_angle`: the widest a drop strays, 15 degrees, before it is scaled by `1.5 - velocity`.
const STRAY: f32 = 15.0 * std::f32::consts::PI / 180.0;

/// `source_offset` and `max_distance`.
const SOURCE_OFFSET: f32 = 20.0;
const MAX_DISTANCE: f32 = SOURCE_OFFSET * 1.5;

/// Distance ahead along the camera's look at which `Born` aims the drops, in metres.
const AIM: f32 = 5.0;

/// Time constant in seconds by which the fall's aim, pace and lean ease to their targets.
const EASING: f32 = 1.0;

/// Fall of the rain, as the extended engine's `CEffect_Rain::Born` and `Prepare` send each drop off, for every drop
/// mode.
///
/// Drops lean against the negated `wind_direction` by the wind's velocity and the rain's own gust. They stray less and
/// fall faster the harder it blows, and start ahead of where the camera looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RainFall {
  /// Direction of the fall, in renderer space.
  pub axis: Vec3,
  /// Widest angle a drop strays from the axis, in radians.
  pub stray: f32,
  /// Height over the eye at which a drop starts, and the farthest it falls, in metres.
  pub source_offset: f32,
  pub max_distance: f32,
  /// Side of the square the drops fall over, in metres.
  pub side: f32,
  /// Offset of that square from the eye, in renderer `x` and `z`.
  pub aim: Vec2,
  /// Factor the wind puts on the drops' own speeds.
  pub pace: f32,
  /// Share of the most drops that falls at the rain's density, `0.01 * (1 + factor * 99)` (`dxRainRender::Render`).
  pub share: f32,
}

impl RainFall {
  /// `source_radius`, and `ssfx_rain_drops_setup`'s radius. `Born` places a drop within half of it either way, so it is
  /// the side of the square.
  pub(crate) const SIDE: f32 = 15.0;

  /// Creates the fall of one `frame`.
  pub(crate) fn new(frame: &RainFrame<'_>) -> Self {
    let density: f32 = frame.rain.density.clamp(0.0, 1.0);
    let velocity: f32 = frame.wind.get_strength();
    let lean: f32 = (velocity + frame.gust.rain).clamp(0.0, 1.0);

    Self {
      axis: Self::get_axis(MAX_LEAN * lean, -frame.wind.direction),
      stray: STRAY * (1.5 - velocity),
      source_offset: SOURCE_OFFSET,
      max_distance: MAX_DISTANCE,
      side: Self::SIDE,
      aim: frame.aim,
      pace: (velocity * 1.5).clamp(0.5, 1.0),
      share: 0.01 * (1.0 + density * 99.0),
    }
  }

  /// Returns the offset of the drops' square from the eye: `aim` eased over `step` seconds towards `Born`'s aim along
  /// `look` (`mad(view, dir, 5)` without its height), or that aim itself without a previous one.
  pub(crate) fn ease_aim(aim: Option<Vec2>, look: Vec3, step: f32) -> Vec2 {
    let target: Vec2 = Vec2::new(look.x, look.z) * AIM;

    aim.map_or(target, |aim| aim.lerp(target, Self::get_following(step)))
  }

  /// Returns the share of the way to its target an eased value goes in `step` seconds.
  pub(crate) fn get_following(step: f32) -> f32 {
    1.0 - (-step / EASING).exp()
  }

  /// Returns how many of `most` drops fall at the rain's density.
  pub(crate) fn get_count(&self, most: f32) -> u32 {
    (self.share * most) as u32
  }

  /// Returns `axis.setHP(heading, pitch - PI / 2)`, which leans `pitch` from straight down, with the engine's `z`
  /// negated into renderer space.
  fn get_axis(pitch: f32, heading: f32) -> Vec3 {
    let pitch: f32 = pitch - FRAC_PI_2;

    Vec3::new(
      -pitch.cos() * heading.sin(),
      pitch.sin(),
      -(pitch.cos() * heading.cos()),
    )
  }
}
