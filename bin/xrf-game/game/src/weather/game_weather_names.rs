use xrf_level_source::LevelEnvironment;

/// The names the game's weather plays by, taken once from the level's environment as the load read it: the cycles the
/// level offers that the game has, each once in the order its `weathers` lists them (Atmosfear's presets or a graph's
/// states as `xrf-environment` resolves them), and every cycle and effect the game has.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct GameWeatherNames {
  pub offered: Vec<String>,
  pub cycles: Vec<String>,
  pub effects: Vec<String>,
}

impl GameWeatherNames {
  /// The names `environment` holds.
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
