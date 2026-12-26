use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_math::glam::Vec4;

/// Crosshair settings from `[hud_cursor]` (`CHUDCrosshair::Load`), with lengths as shares of the screen's width.
///
/// Missing or invalid keys keep the defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameCrosshairConfig {
  /// Arm length (`cross_length`).
  pub(crate) length: f32,
  /// Base gap, and the lowest value of the dispersion's gap added to it (`min_radius`).
  pub(crate) min_radius: f32,
  /// Highest value of the dispersion's gap (`max_radius`).
  pub(crate) max_radius: f32,
  /// Red, green, blue and alpha from 0 to 1 (`cross_color`).
  pub(crate) color: Vec4,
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

  /// Reads the crosshair from `system`'s `[hud_cursor]`.
  ///
  /// A missing section, or a missing or invalid key, is added to `issues` and keeps the defaults.
  pub(crate) fn of_system(system: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    system
      .require_section(Self::SECTION, issues)
      .map_or_else(Self::default, |mut section| Self::read(&mut section))
  }

  /// Reads the crosshair from its section. Missing or invalid keys are issues and keep the defaults, since X-Ray
  /// requires every key.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      length: section.require_or("cross_length", defaults.length),
      min_radius: section.require_or("min_radius", defaults.min_radius),
      max_radius: section.require_or("max_radius", defaults.max_radius),
      color: section.require_or("cross_color", defaults.color),
    }
  }

  /// Returns the gap for a `dispersion` in radians, seen through a lens whose half width has `half_width_tangent`.
  ///
  /// As in `CHUDCrosshair::SetDispersion`, it is `min_radius` plus `sin(dispersion)` across the half width. The second
  /// term is clamped to the minimum first and to the maximum after, as X-Ray's `clamp` does.
  pub(crate) fn get_radius(&self, dispersion: f32, half_width_tangent: f32) -> f32 {
    let target: f32 = dispersion.sin().abs() / (2.0 * half_width_tangent);
    let clamped: f32 = if target < self.min_radius {
      self.min_radius
    } else if target > self.max_radius {
      self.max_radius
    } else {
      target
    };

    self.min_radius + clamped
  }

  /// Returns the colour as unmultiplied 8-bit RGBA.
  pub(crate) fn get_rgba(&self) -> [u8; 4] {
    (self.color.clamp(Vec4::ZERO, Vec4::ONE) * 255.0)
      .round()
      .to_array()
      .map(|channel| channel as u8)
  }
}
