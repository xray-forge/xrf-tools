use std::sync::Arc;

use xrf_environment::{EnvironmentCatalog, LevelWeather, WeatherCycle, WeatherCycleKind, WeatherGraphs};
use xrf_level_source::LevelEnvironment;
use xrf_level_source::fixtures::new_catalog;

use crate::level::LevelMapWeather;
use crate::tests::fixtures::new_keyframe;

/// Name of a cycle without keyframes.
const EMPTY: &str = "empty";

/// Weathers of a game with `cycles`, whose level plays `clear`. The cycle [`EMPTY`] has no keyframe.
fn new_environment(cycles: &[&str]) -> LevelEnvironment {
  let mut catalog: EnvironmentCatalog = new_catalog();

  catalog.cycles = cycles
    .iter()
    .map(|name| WeatherCycle {
      file: format!("environment\\weathers\\{name}.ltx"),
      keyframes: if *name == EMPTY {
        Vec::new()
      } else {
        vec![new_keyframe()]
      },
      kind: WeatherCycleKind::Cycle,
      name: (*name).to_owned(),
    })
    .collect();

  LevelEnvironment {
    catalog: Arc::new(catalog),
    weather: LevelWeather::resolve("zaton", "clear", &WeatherGraphs::default()),
  }
}

fn choose(cycles: &[&str], asked: Option<&str>) -> Option<String> {
  LevelMapWeather::choose(&new_environment(cycles), asked).unwrap()
}

#[test]
fn draws_in_the_weather_asked_for_or_the_maps_or_the_levels_own() {
  assert_eq!(choose(&["clear", "map", "rain"], Some("rain")).as_deref(), Some("rain"));
  assert_eq!(choose(&["clear", "map", "rain"], None).as_deref(), Some("map"));
  assert_eq!(choose(&["clear", "rain"], None).as_deref(), Some("clear"));
  assert_eq!(choose(&[], None), None);
}

#[test]
fn refuses_a_weather_that_has_nothing_to_play_and_never_defaults_to_it() {
  let error: String = LevelMapWeather::choose(&new_environment(&[EMPTY]), Some(EMPTY))
    .unwrap_err()
    .to_string();

  assert!(error.contains("no keyframe"), "{error}");
  assert_eq!(choose(&[EMPTY], None), None);
}

#[test]
fn refuses_a_weather_the_game_does_not_have() {
  let error: String = LevelMapWeather::choose(&new_environment(&["clear"]), Some("map"))
    .unwrap_err()
    .to_string();

  assert!(error.contains("'map'"), "{error}");
}
