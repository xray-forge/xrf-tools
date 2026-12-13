//! The cycles a level offers and the one a viewer starts it in, the game's own where its `weathers` names none.

use std::sync::Arc;

use xrf_environment::{EnvironmentCatalog, LevelWeather, WeatherCycle, WeatherCycleKind, WeatherGraphs};

use crate::fixtures::new_catalog;
use crate::parts::LevelEnvironment;

fn new_cycle(name: &str) -> WeatherCycle {
  WeatherCycle {
    file: format!("environment\\weathers\\{name}.ltx"),
    keyframes: Vec::new(),
    kind: WeatherCycleKind::Cycle,
    name: name.to_owned(),
  }
}

/// Creates a level whose `weathers` is `key`, in a game holding `cycles` sorted as the catalog sorts them.
fn new_environment(key: &str, cycles: &[&str]) -> LevelEnvironment {
  let mut catalog: EnvironmentCatalog = new_catalog();

  catalog.cycles = cycles.iter().map(|name| new_cycle(name)).collect();

  LevelEnvironment {
    catalog: Arc::new(catalog),
    weather: LevelWeather::resolve("zaton", key, &WeatherGraphs::default()),
  }
}

fn list_offered(environment: &LevelEnvironment) -> Vec<&str> {
  environment
    .list_offered()
    .into_iter()
    .map(|cycle| cycle.name.as_str())
    .collect()
}

fn get_start_cycle(environment: &LevelEnvironment) -> Option<&str> {
  environment.get_start_cycle().map(|cycle| cycle.name.as_str())
}

#[test]
fn offers_and_starts_in_the_cycles_weathers_resolves_to_that_the_game_has() {
  let environment: LevelEnvironment = new_environment("{+surge} w_storm, w_clear", &["[default]", "w_clear", "w_rain"]);

  assert_eq!(list_offered(&environment), vec!["w_clear"]);
  assert_eq!(get_start_cycle(&environment), Some("w_clear"));
}

#[test]
fn starts_in_the_games_default_where_weathers_names_no_cycle_it_has() {
  // A weather script of its own composes the names it plays from `atmosfear`, which names no cycle.
  let environment: LevelEnvironment = new_environment("atmosfear", &["Indoor", "[default]", "af3_clear"]);

  assert!(list_offered(&environment).is_empty());
  assert_eq!(get_start_cycle(&environment), Some("[default]"));
}

#[test]
fn starts_in_the_games_first_cycle_where_it_has_no_default() {
  let environment: LevelEnvironment = new_environment("atmosfear", &["Indoor", "af3_clear"]);

  assert_eq!(get_start_cycle(&environment), Some("Indoor"));
  assert_eq!(get_start_cycle(&new_environment("atmosfear", &[])), None);
}
