use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

/// Head bob settings from `[bobbing_effector]` (`CEffectorBobbing`): the view's swing in radians and metres, and its
/// pace in radians a second, walking, running and limping. Defaults are Anomaly's, the limp's Call of Pripyat's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameHeadBobConfig {
  /// Swing walking (`walk_amplitude`).
  pub(crate) walk_amplitude: f32,
  /// Swing running or sprinting (`run_amplitude`).
  pub(crate) run_amplitude: f32,
  /// Swing limping (`limp_amplitude`).
  pub(crate) limp_amplitude: f32,
  /// Pace walking (`walk_speed`).
  pub(crate) walk_speed: f32,
  /// Pace running or sprinting (`run_speed`).
  pub(crate) run_speed: f32,
  /// Pace limping (`limp_speed`).
  pub(crate) limp_speed: f32,
}

impl Default for GameHeadBobConfig {
  fn default() -> Self {
    Self {
      walk_amplitude: 0.005,
      run_amplitude: 0.0075,
      limp_amplitude: 0.011,
      walk_speed: 6.26,
      run_speed: 6.74,
      limp_speed: 6.0,
    }
  }
}

impl GameHeadBobConfig {
  /// Section holding the head bob (`BOBBING_SECT`).
  pub(crate) const SECTION: &'static str = "bobbing_effector";

  /// Reads the head bob from `system`'s `[bobbing_effector]`; a missing section is an issue in `issues` and keeps
  /// Anomaly's values, as is each missing or invalid key.
  pub(crate) fn of_system(system: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    system
      .require_section(Self::SECTION, issues)
      .map_or_else(Self::default, |mut section| Self::read(&mut section))
  }

  /// Reads the head bob from its section. Missing or invalid keys are issues and keep Anomaly's values, as X-Ray reads
  /// each unconditioned.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      walk_amplitude: section.require_or("walk_amplitude", defaults.walk_amplitude),
      run_amplitude: section.require_or("run_amplitude", defaults.run_amplitude),
      limp_amplitude: section.require_or("limp_amplitude", defaults.limp_amplitude),
      walk_speed: section.require_or("walk_speed", defaults.walk_speed),
      run_speed: section.require_or("run_speed", defaults.run_speed),
      limp_speed: section.require_or("limp_speed", defaults.limp_speed),
    }
  }
}
