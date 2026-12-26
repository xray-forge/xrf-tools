use serde::Serialize;
use xrf_ltx::Condlist;

use crate::level::level_weather_option::LevelWeatherOption;
use crate::level::weather_graph::WeatherGraph;
use crate::level::weather_graphs::WeatherGraphs;

/// The cycles a level can play: the `weathers` condlist of its `game.ltx` section, resolved against
/// `dynamic_weather_graphs.ltx` as the game's weather script does.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelWeather {
  pub level: String,
  /// The `weathers` key as written, `[default]` where the level writes none.
  pub key: String,
  /// Every cycle the key can play, in the order its branches and graphs list them.
  pub options: Vec<LevelWeatherOption>,
}

impl LevelWeather {
  /// The key `level_weathers.script` reads for a level without `weathers`.
  pub const DEFAULT_KEY: &'static str = "[default]";

  /// Resolves a level's `weathers` from every result its condlist can pick.
  ///
  /// A graph gives its states, `atmosfear` on the extended engine its presets, and any other name the cycle of that
  /// name. A condlist that does not parse is taken as one name.
  pub fn resolve(level: &str, key: &str, graphs: &WeatherGraphs) -> Self {
    let key: String = key.trim().to_owned();
    let picks: Vec<String> = match Condlist::parse(&key) {
      Ok(condlist) => condlist
        .branches
        .into_iter()
        .filter_map(|branch| branch.result)
        .collect(),
      Err(_) => vec![key.clone()],
    };

    let mut options: Vec<LevelWeatherOption> = Vec::new();

    for pick in picks {
      for option in Self::resolve_pick(&pick, graphs) {
        if !options.contains(&option) {
          options.push(option);
        }
      }
    }

    Self {
      key,
      level: level.to_owned(),
      options,
    }
  }

  /// Resolves one result of the condlist. Atmosfear's states are read only on the extended engine, so a vanilla read
  /// takes `atmosfear` as a cycle's name.
  fn resolve_pick(pick: &str, graphs: &WeatherGraphs) -> Vec<LevelWeatherOption> {
    if pick == WeatherGraphs::ATMOSFEAR && !graphs.atmosfear.is_empty() {
      return graphs
        .atmosfear
        .iter()
        .flat_map(|cycle| {
          cycle.presets.iter().map(|preset| LevelWeatherOption {
            cycle: preset.clone(),
            graph: Some(WeatherGraphs::ATMOSFEAR.to_owned()),
            state: Some(cycle.state.clone()),
          })
        })
        .collect();
    }

    if let Some(graph) = graphs.find_graph(pick) {
      return graph
        .states
        .iter()
        .map(|state| LevelWeatherOption {
          cycle: WeatherGraph::cycle_of(&state.state),
          graph: Some(graph.name.clone()),
          state: Some(state.state.clone()),
        })
        .collect();
    }

    vec![LevelWeatherOption {
      cycle: pick.to_owned(),
      graph: None,
      state: None,
    }]
  }
}
