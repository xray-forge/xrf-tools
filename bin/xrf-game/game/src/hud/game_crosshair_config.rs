use xrf_game_config::ConfigReader;
use xrf_math::glam::Vec4;

/// Crosshair settings from `[hud_cursor]` (`CHUDCrosshair::Load`): arm length and the bounds of the gap a firearm's
/// dispersion opens, as shares of the screen's width, and the colour. Defaults are Anomaly's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameCrosshairConfig {
  /// Arm length (`cross_length`).
  pub length: f32,
  /// Narrowest gap (`min_radius`).
  pub min_radius: f32,
  /// Widest gap (`max_radius`).
  pub max_radius: f32,
  /// Red, green, blue and alpha from 0 to 1 (`cross_color`).
  pub color: Vec4,
}

impl Default for GameCrosshairConfig {
  fn default() -> Self {
    Self {
      length: 0.001,
      min_radius: 0.0,
      max_radius: 0.0,
      color: Vec4::new(0.7, 0.7, 0.7, 0.5),
    }
  }
}

impl GameCrosshairConfig {
  /// Section holding the crosshair (`HUD_CURSOR_SECTION`).
  pub(crate) const SECTION: &'static str = "hud_cursor";

  /// Reads the crosshair from its section. Missing or invalid keys are issues and keep Anomaly's values, as X-Ray reads
  /// each unconditioned.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      length: section.require_or("cross_length", defaults.length),
      min_radius: section.require_or("min_radius", defaults.min_radius),
      max_radius: section.require_or("max_radius", defaults.max_radius),
      color: section.require_or("cross_color", defaults.color),
    }
  }

  /// Returns the gap the crosshair shows: X-Ray's narrowest gap plus the dispersion's own, clamped low first and high
  /// second as its `clamp` does. The game fires without dispersion, so the dispersion's gap is zero clamped.
  pub(crate) fn get_radius(&self) -> f32 {
    let dispersion: f32 = if 0.0 < self.min_radius {
      self.min_radius
    } else {
      self.max_radius.min(0.0)
    };

    self.min_radius + dispersion
  }

  /// Returns the colour as unmultiplied 8-bit RGBA.
  pub(crate) fn get_rgba(&self) -> [u8; 4] {
    (self.color.clamp(Vec4::ZERO, Vec4::ONE) * 255.0)
      .round()
      .to_array()
      .map(|channel| channel as u8)
  }
}
