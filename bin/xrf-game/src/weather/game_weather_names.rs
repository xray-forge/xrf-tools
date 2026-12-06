use xrf_level_source::LevelEnvironment;

/// Weather names taken once from the loaded level environment: the offered cycles the game has, once each in `weathers`
/// order (Atmosfear presets or graph states as `xrf-environment` resolves them), and every game cycle and effect.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameWeatherNames {
  pub offered: Vec<String>,
  pub cycles: Vec<String>,
  pub effects: Vec<String>,
}

impl GameWeatherNames {
  /// Reads the names `environment` holds.
  pub(crate) fn read(environment: &LevelEnvironment) -> Self {
    let mut offered: Vec<String> = Vec::new();

    for option in &environment.weather.options {
      if environment.catalog.find_cycle(&option.cycle).is_some() && !offered.contains(&option.cycle) {
        offered.push(option.cycle.clone());
      }
    }

    Self {
      offered,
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
