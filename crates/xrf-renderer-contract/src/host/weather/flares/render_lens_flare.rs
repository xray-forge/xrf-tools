use crate::host::weather::flares::render_flare::RenderFlare;
use crate::host::weather::flares::render_sun_sprite::RenderSunSprite;

/// Lens flare of a sun or a moon: its sprite, the flares and the gradient, and its fade times.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderLensFlare {
  /// Sprite in the sky, or `None` when the section draws none.
  pub sprite: Option<RenderSunSprite>,
  pub flares: Vec<RenderFlare>,
  pub gradient: Option<RenderFlare>,
  /// Time this sun takes to appear, in game seconds.
  pub rise_time: f32,
  /// Time this sun takes to disappear, in game seconds.
  pub down_time: f32,
}
