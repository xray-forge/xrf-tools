use xrf_level_source::LevelEnvironment;

/// Weather names of a loaded level: the cycles it offers, its start cycle, and every cycle and effect of the game.
///
/// The offered cycles are listed once each, in the order of `weathers` as `xrf-environment` resolves it from Atmosfear
/// presets or graph states.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GameWeatherNames {
  pub offered: Vec<String>,
  /// First offered cycle, or the game's own when the level offers none (`LevelEnvironment::get_start_cycle`).
  ///
  /// `None` only when the game has no cycle.
  pub start: Option<String>,
  pub cycles: Vec<String>,
  pub effects: Vec<String>,
}

impl GameWeatherNames {
  /// Reads the names of `environment`.
  pub(crate) fn read(environment: &LevelEnvironment) -> Self {
    Self {
      offered: environment
        .list_offered()
        .into_iter()
        .map(|cycle| cycle.name.clone())
        .collect(),
      start: environment.get_start_cycle().map(|cycle| cycle.name.clone()),
      cycles: environment
        .catalog
        .cycles
        .iter()
        .map(|cycle| cycle.name.clone())
        .collect(),
      effects: environment
        .catalog
        .effects
        .iter()
        .map(|effect| effect.name.clone())
        .collect(),
    }
  }
}
