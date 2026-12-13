use xrf_level_source::LevelEnvironment;

/// Weather names taken once from the loaded level environment: the offered cycles the game has, once each in `weathers`
/// order (Atmosfear presets or graph states as `xrf-environment` resolves them), the cycle the level starts in, and
/// every game cycle and effect.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameWeatherNames {
  pub offered: Vec<String>,
  /// The first offered, or the game's own where the level offers none (`LevelEnvironment::get_start_cycle`); `None`
  /// only where the game has no cycle.
  pub start: Option<String>,
  pub cycles: Vec<String>,
  pub effects: Vec<String>,
}

impl GameWeatherNames {
  /// Reads the names `environment` holds.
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
