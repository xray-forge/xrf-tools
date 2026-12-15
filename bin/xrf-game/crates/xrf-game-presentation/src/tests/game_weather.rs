use std::cell::RefCell;

use xrf_game_console::ConsoleAnswer;
use xrf_world::{WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::fixtures::fixture_presentation::names;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_view::GameWeatherView;

/// Request made of a view, in order.
#[derive(Clone, Debug, PartialEq)]
enum Asked {
  Play {
    play: WorldWeatherPlay,
    transition: WorldWeatherTransition,
  },
  Effect {
    name: Option<String>,
  },
}

/// View double keeping requests and reporting nothing.
#[derive(Default)]
struct TestView(RefCell<Vec<Asked>>);

impl TestView {
  fn take(&self) -> Vec<Asked> {
    std::mem::take(&mut self.0.borrow_mut())
  }
}

impl GameWeatherView for TestView {
  fn play_weather(&self, play: WorldWeatherPlay, transition: WorldWeatherTransition) {
    self.0.borrow_mut().push(Asked::Play { play, transition });
  }

  fn play_weather_effect(&self, name: Option<&str>) {
    self.0.borrow_mut().push(Asked::Effect {
      name: name.map(str::to_owned),
    });
  }

  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    None
  }
}

fn play(name: &str, transition: WorldWeatherTransition) -> Asked {
  Asked::Play {
    play: WorldWeatherPlay::Cycle {
      name: String::from(name),
    },
    transition,
  }
}

/// Creates a level offering two of four game cycles, Atmosfear clear presets first, with one effect.
fn create_weather() -> GameWeather {
  GameWeather::new(GameWeatherNames {
    offered: names(&["w_clear1", "w_clear2"]),
    start: Some(String::from("w_clear1")),
    cycles: names(&["w_clear1", "w_clear2", "w_rain1", "w_indoor_default"]),
    effects: names(&["fx_surge_day_3"]),
  })
}

/// Creates a level whose `weathers` names no cycle the game has, starting in the game's own.
fn create_unfollowed_weather() -> GameWeather {
  GameWeather::new(GameWeatherNames {
    offered: Vec::new(),
    start: Some(String::from("[default]")),
    cycles: names(&["[default]", "af3_clear"]),
    effects: Vec::new(),
  })
}

#[test]
fn starts_in_the_games_own_cycle_and_says_so_where_the_level_offers_none() {
  let view: TestView = TestView::default();
  let mut weather: GameWeather = create_unfollowed_weather();

  weather.start(&view);

  assert_eq!(view.take(), vec![play("[default]", WorldWeatherTransition::Cut)]);
  assert_eq!(
    GameConsoleWeather {
      weather: &mut weather,
      view: &view,
    }
    .list(false)
    .lines,
    vec![
      "The level offers no cycle the game has, so it starts in [default]",
      "2 more cycles the game has: weather list all lists every one"
    ]
  );
}

#[test]
fn starts_in_the_levels_first_offered_cycle_at_once() {
  let view: TestView = TestView::default();
  let mut weather: GameWeather = create_weather();

  weather.start(&view);

  assert_eq!(view.take(), vec![play("w_clear1", WorldWeatherTransition::Cut)]);
  assert_eq!(weather.get_cycle(), Some("w_clear1"));
}

#[test]
fn plays_none_where_the_game_has_no_cycle() {
  let view: TestView = TestView::default();
  let mut weather: GameWeather = GameWeather::new(GameWeatherNames::default());

  weather.start(&view);

  assert!(view.take().is_empty());
  assert_eq!(weather.get_cycle(), None);
}

#[test]
fn sets_any_cycle_the_game_has_fading_unless_cut_and_refuses_one_it_has_not() {
  let view: TestView = TestView::default();
  let mut weather: GameWeather = create_weather();
  let mut context: GameConsoleWeather<'_> = GameConsoleWeather {
    weather: &mut weather,
    view: &view,
  };

  assert_eq!(
    context.set("w_rain1", WorldWeatherTransition::Fade),
    ConsoleAnswer::succeed(vec![String::from("Weather fading to w_rain1")])
  );
  assert_eq!(
    context.set("w_indoor_default", WorldWeatherTransition::Cut),
    ConsoleAnswer::succeed(vec![String::from("Weather cut to w_indoor_default")])
  );
  assert_eq!(
    context.set("w_snow", WorldWeatherTransition::Fade),
    ConsoleAnswer::fail("The game has no weather cycle 'w_snow': weather list names them")
  );
  assert_eq!(
    view.take(),
    vec![
      play("w_rain1", WorldWeatherTransition::Fade),
      play("w_indoor_default", WorldWeatherTransition::Cut)
    ],
    "a refused cycle asks nothing of the view"
  );
}

#[test]
fn plays_and_stops_an_effect_the_game_has_and_a_new_cycle_ends_it() {
  let view: TestView = TestView::default();
  let mut weather: GameWeather = create_weather();
  let mut context: GameConsoleWeather<'_> = GameConsoleWeather {
    weather: &mut weather,
    view: &view,
  };

  assert!(context.set_effect(Some("fx_blowout")).is_failed);
  assert!(!context.set_effect(Some("fx_surge_day_3")).is_failed);
  assert_eq!(context.weather.get_effect(), Some("fx_surge_day_3"));

  context.set("w_clear2", WorldWeatherTransition::Fade);

  assert_eq!(context.weather.get_effect(), None);
  assert!(!context.set_effect(None).is_failed);
  assert_eq!(
    view.take(),
    vec![
      Asked::Effect {
        name: Some(String::from("fx_surge_day_3"))
      },
      play("w_clear2", WorldWeatherTransition::Fade),
      Asked::Effect { name: None }
    ]
  );
}

#[test]
fn lists_the_offered_cycles_first_marked_and_every_cycle_when_asked() {
  let view: TestView = TestView::default();
  let mut weather: GameWeather = create_weather();
  let context: GameConsoleWeather<'_> = GameConsoleWeather {
    weather: &mut weather,
    view: &view,
  };

  assert_eq!(
    context.list(false).lines,
    vec![
      "w_clear1 (the level starts in it)",
      "w_clear2",
      "2 more cycles the game has: weather list all lists every one"
    ]
  );
  assert_eq!(context.list(true).lines.len(), 4);
}

#[test]
fn shows_the_cycle_asked_and_that_no_report_came_yet_without_waiting() {
  let view: TestView = TestView::default();
  let mut weather: GameWeather = create_weather();

  assert_eq!(
    GameConsoleWeather {
      weather: &mut weather,
      view: &view,
    }
    .show()
    .lines,
    vec!["No weather plays: the game has no cycle; weather set plays one"]
  );

  weather.start(&view);

  assert_eq!(
    GameConsoleWeather {
      weather: &mut weather,
      view: &view,
    }
    .show()
    .lines,
    vec![
      "Cycle w_clear1",
      "Not reported yet: the world is still reading the cycle"
    ]
  );
}
