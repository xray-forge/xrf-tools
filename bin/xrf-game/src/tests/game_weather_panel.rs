use std::sync::Mutex;
use std::time::{Duration, Instant};

use xrf_engine_target::XrayEngine;
use xrf_environment::{EnvironmentSection, WeatherDescriptor, WeatherKeyframe};
use xrf_game_console::ConsoleReply;
use xrf_game_devtools::{DevtoolsWeather, DevtoolsWeatherRequest};
use xrf_game_loop::{GameLoop, LoopClock, LoopPace, LoopSession, LoopStepper};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::fixtures::fixture_states::state;
use xrf_game_state::{GamePauseReason, GameState};
use xrf_world::{WorldWeatherEffectReport, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::console::game_console::GameConsole;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::render::game_frame_times::GameFrameTimes;
use crate::tests::fixtures::{StubView, console, create_lent, extensions, lend_play, names};
use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_source::GamePanelSource;
use crate::tools::devtools::game_weather_panel::GameWeatherPanel;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_view::GameWeatherView;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// View double reporting weather at 09:30 between the 09:00 and 10:00 keyframes with `fx_rain` playing.
struct ReportingView;

impl GameWeatherView for ReportingView {
  fn play_weather(&self, _: WorldWeatherPlay, _: WorldWeatherTransition) {}

  fn play_weather_effect(&self, _: Option<&str>) {}

  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    let keyframe: WeatherKeyframe = WeatherKeyframe {
      time: None,
      section: EnvironmentSection::new("09:00:00", "weathers\\w_rain1.ltx"),
    };

    Some(WorldWeatherReport {
      time: 9.5 * 3600.0,
      between: [9.0 * 3600.0, 10.0 * 3600.0],
      weight: 0.5,
      effect: Some(WorldWeatherEffectReport {
        name: String::from("fx_rain"),
        remaining: 30.0,
      }),
      modifiers: 2,
      current: Box::new(WeatherDescriptor::new(&keyframe, XrayEngine::Vanilla)),
      ambient: None,
    })
  }
}

/// Creates a level offering two of three game cycles, the second asked to play, with one effect.
fn create_weather() -> GameWeather {
  let mut weather: GameWeather = GameWeather::new(GameWeatherNames {
    offered: names(&["w_clear1", "w_rain1"]),
    start: Some(String::from("w_clear1")),
    cycles: names(&["w_clear1", "w_rain1", "w_storm1"]),
    effects: names(&["fx_rain"]),
  });

  weather.play(&StubView, "w_rain1", WorldWeatherTransition::Cut);
  weather
}

/// Fills the panel with `game_loop` and `weather` running or none and `view` reporting, lending the published loop pace
/// as a build lends it from its presentation status.
fn fill(
  panel: &mut GameWeatherPanel,
  game: Option<(&GameLoop<GameState>, &GameWeather)>,
  view: &dyn GameWeatherView,
) -> DevtoolsWeather {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelContext {
    weather_view: view,
    game_loop: game.map(|(game_loop, _)| game_loop),
    pace: game.map(|(game_loop, _)| game_loop.get_snapshots().get_pace()),
    weather: game.map(|(_, weather)| weather),
    ..create_lent(&store, &frame_times)
  });

  panel.get_view_mut().get_weather_mut().clone()
}

/// Starts a loop over the test field and returns once its first frame came.
fn start_loop() -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession::default(),
  )
  .expect("a loop");
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_snapshots().get_latest().is_none() {
    assert!(Instant::now() < deadline, "no frame came");
    std::thread::sleep(Duration::from_millis(5));
  }

  game
}

#[test]
fn says_no_game_runs_and_sets_nothing_without_one() {
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let shown: DevtoolsWeather = fill(&mut panel, None, &ReportingView);
  let reason: Option<&str> = Some("No game runs: wait for the one opening, or start one with 'start <spawn>'");

  assert_eq!(
    shown.now,
    ["No game runs: wait for the one opening, or start one with 'start <spawn>'"]
  );
  assert_eq!(shown.weather_unavailable.as_deref(), reason);
  assert_eq!(shown.time_unavailable.as_deref(), reason);
  assert_eq!(shown.pace_unavailable.as_deref(), reason);
  assert!(!shown.is_paused);
  assert!(shown.cycles.is_empty() && shown.mix.is_empty());
}

#[test]
fn shows_the_pace_and_offers_resume_while_the_developer_holds_the_game() {
  let game: GameLoop<GameState> = start_loop();
  let weather: GameWeather = create_weather();
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let running: DevtoolsWeather = fill(&mut panel, Some((&game, &weather)), &ReportingView);

  assert_eq!(running.now[1], "Game running");
  assert!(!running.is_paused);
  assert_eq!(running.pace_unavailable, None);

  let tick: u64 = match game
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause")
    .pace
  {
    LoopPace::Paused { tick, .. } => tick,
    pace => panic!("a pause left the loop {pace}"),
  };
  let paused: DevtoolsWeather = fill(&mut panel, Some((&game, &weather)), &ReportingView);

  assert_eq!(paused.now[1], format!("Game paused at tick {tick} by developer"));
  assert!(paused.is_paused);
}

#[test]
fn shows_the_day_the_offered_cycles_the_one_asked_and_the_report_with_its_mix() {
  let game: GameLoop<GameState> = start_loop();
  let weather: GameWeather = create_weather();
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let shown: DevtoolsWeather = fill(&mut panel, Some((&game, &weather)), &ReportingView);

  assert_eq!(
    shown.cycles,
    ["w_clear1", "w_rain1"],
    "only the cycles the level offers"
  );
  assert_eq!(shown.cycle.as_deref(), Some("w_rain1"), "the cycle playing shown");
  assert_eq!(shown.effects, ["fx_rain"]);
  assert_eq!(
    shown.effect.as_deref(),
    Some("fx_rain"),
    "as the world reports it playing"
  );
  assert_eq!(shown.next_keyframe.as_deref(), Some("10:00"));
  assert!(shown.time_factor.is_some() && !shown.time_of_day.is_empty());
  assert_eq!(shown.weather_unavailable, None);
  assert_eq!(shown.time_unavailable, None);
  assert!(shown.now[0].contains(" game time at "), "{:?}", shown.now);
  assert_eq!(shown.now[1], "Game running");
  assert_eq!(shown.now[2], "Cycle w_rain1");
  assert_eq!(
    shown.now[3],
    "At 09:30, between the keyframes of 09:00 and 10:00, 50 % of the way"
  );
  assert_eq!(shown.now[4], "Effect fx_rain playing, 30 s left");
  assert!(shown.mix.format_lines()[0].starts_with("value"));
  assert!(
    shown
      .mix
      .format_lines()
      .iter()
      .any(|line| line.starts_with("modifiers in reach") && line.ends_with('2'))
  );
}

#[test]
fn makes_each_ask_the_console_line_that_sets_it() {
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let weather: &mut DevtoolsWeather = panel.get_view_mut().get_weather_mut();

  weather.ask(DevtoolsWeatherRequest::Cycle {
    name: String::from("w_rain1"),
    is_cut: false,
  });
  weather.ask(DevtoolsWeatherRequest::Cycle {
    name: String::from("w_storm1"),
    is_cut: true,
  });
  weather.ask(DevtoolsWeatherRequest::Effect(Some(String::from("fx_rain"))));
  weather.ask(DevtoolsWeatherRequest::Effect(None));
  weather.ask(DevtoolsWeatherRequest::TimeOfDay(String::from("21:00")));
  weather.ask(DevtoolsWeatherRequest::TimeFactor(10.0));
  weather.ask(DevtoolsWeatherRequest::TimeFactor(37.5));
  weather.ask(DevtoolsWeatherRequest::Pause(true));
  weather.ask(DevtoolsWeatherRequest::Pause(false));
  weather.ask(DevtoolsWeatherRequest::Step(10));

  let lines: Vec<String> = panel
    .take_asks()
    .into_iter()
    .map(|GamePanelAsk::Console(line)| line)
    .collect();

  assert_eq!(
    lines,
    [
      "weather set w_rain1",
      "weather set w_storm1 cut",
      "weather fx fx_rain",
      "weather fx",
      "time 21:00",
      "time factor 10",
      "time factor 37.5",
      "pause on",
      "pause off",
      "step 10"
    ]
  );
  assert!(panel.take_asks().is_empty(), "taken once");
}

#[test]
fn refuses_a_cycle_no_line_takes_under_the_pickers_until_one_is_taken() {
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();

  panel
    .get_view_mut()
    .get_weather_mut()
    .ask(DevtoolsWeatherRequest::Cycle {
      name: String::from("w clear"),
      is_cut: false,
    });

  assert!(panel.take_asks().is_empty(), "no line holds a cycle of two words");
  assert_eq!(
    panel.get_view_mut().get_weather_mut().weather_refusal.as_deref(),
    Some("cycle is one word, not 'w clear'")
  );

  panel
    .get_view_mut()
    .get_weather_mut()
    .ask(DevtoolsWeatherRequest::Effect(None));

  assert_eq!(panel.take_asks().len(), 1);
  assert_eq!(panel.get_view_mut().get_weather_mut().weather_refusal, None);
}

#[test]
fn has_the_console_refuse_the_time_with_no_game_as_it_refuses_a_typed_line() {
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut extensions: GameExtensions = extensions();
  let mut console: GameConsole = console();

  panel
    .get_view_mut()
    .get_weather_mut()
    .ask(DevtoolsWeatherRequest::TimeOfDay(String::from("21:00")));

  for GamePanelAsk::Console(line) in panel.take_asks() {
    let ConsoleReply::Now(answer) = console.execute(
      lend_play(&mut store, &mut extensions, &mut GameWindowInput::default()),
      None,
      &line,
    ) else {
      panic!("'{line}' answered later");
    };

    assert!(answer.is_failed, "{answer:?}");
  }
}
