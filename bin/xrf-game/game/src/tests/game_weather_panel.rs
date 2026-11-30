use std::sync::Mutex;
use std::time::{Duration, Instant};

use xrf_engine_target::XrayEngine;
use xrf_environment::{EnvironmentSection, WeatherDescriptor, WeatherKeyframe};
use xrf_game_console::ConsoleReply;
use xrf_game_developer::{DeveloperWeather, DeveloperWeatherAsk};
use xrf_game_loop::{GameLoop, LoopClock, LoopPace, LoopSession, LoopStepper};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_world::{WorldWeatherEffectReport, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::console::game_console::GameConsole;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_source::GamePanelSource;
use crate::developer::game_panels::GamePanels;
use crate::developer::game_weather_panel::GameWeatherPanel;
use crate::draw::game_debug_view::GameDebugView;
use crate::input::game_window_input::GameWindowInput;
use crate::render::game_frame_times::GameFrameTimes;
use crate::state::game_pause_reason::GamePauseReason;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{ACTOR_VIEW, NOTHING_DRAWN, StillView, console, state};
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;
use crate::weather::game_weather_view::GameWeatherView;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// A view reporting the weather at 09:30 between the 09:00 and 10:00 keyframes, the effect `fx_rain` playing.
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

fn names(list: &[&str]) -> Vec<String> {
  list.iter().map(|name| String::from(*name)).collect()
}

/// A level offering two of the game's three cycles, the second asked to play, with one effect.
fn create_weather() -> GameWeather {
  let mut weather: GameWeather = GameWeather::new(GameWeatherNames {
    offered: names(&["w_clear1", "w_rain1"]),
    cycles: names(&["w_clear1", "w_rain1", "w_storm1"]),
    effects: names(&["fx_rain"]),
  });

  weather.play(&StillView, "w_rain1", WorldWeatherTransition::Cut);
  weather
}

/// What a build lends with `game_loop` and `weather` running, or none, and `view` reporting.
fn fill(
  panel: &mut GameWeatherPanel,
  game: Option<(&GameLoop<GameState>, &GameWeather)>,
  view: &dyn GameWeatherView,
) -> DeveloperWeather {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  panel.fill(&GamePanelLent {
    settings: &store,
    frame_times: &frame_times,
    weather_view: view,
    pick_view: &StillView,
    sound_view: &StillView,
    audio: None,
    game_loop: game.map(|(game_loop, _)| game_loop),
    weather: game.map(|(_, weather)| weather),
    frame_report: None,
    click: None,
    inspected: None,
    viewpoint: &ACTOR_VIEW,
    is_window_input: true,
    drawn: &NOTHING_DRAWN,
    debug_view: GameDebugView::Final,
    process_memory: None,
    now: Instant::now(),
  });

  panel.get_view_mut().get_weather_mut().clone()
}

/// A loop over the test field, answering once its first frame came.
fn start_loop() -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession::default(),
  )
  .expect("a loop");
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_feed().get_latest().is_none() {
    assert!(Instant::now() < deadline, "no frame came");
    std::thread::sleep(Duration::from_millis(5));
  }

  game
}

#[test]
fn says_no_game_runs_and_sets_nothing_without_one() {
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let shown: DeveloperWeather = fill(&mut panel, None, &ReportingView);
  let reason: Option<&str> = Some("No game runs yet: the level is still opening");

  assert_eq!(shown.now, ["No game runs yet: the level is still opening"]);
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
  let running: DeveloperWeather = fill(&mut panel, Some((&game, &weather)), &ReportingView);

  assert_eq!(running.now[1], "Game running");
  assert!(!running.is_paused);
  assert_eq!(running.pace_unavailable, None);

  let tick: u64 = match game
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause")
  {
    LoopPace::Paused { tick, .. } => tick,
    pace => panic!("a pause left the loop {pace}"),
  };
  let paused: DeveloperWeather = fill(&mut panel, Some((&game, &weather)), &ReportingView);

  assert_eq!(paused.now[1], format!("Game paused at tick {tick} by developer"));
  assert!(paused.is_paused);
}

#[test]
fn shows_the_day_the_offered_cycles_the_one_asked_and_the_report_with_its_mix() {
  let game: GameLoop<GameState> = start_loop();
  let weather: GameWeather = create_weather();
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let shown: DeveloperWeather = fill(&mut panel, Some((&game, &weather)), &ReportingView);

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
  let weather: &mut DeveloperWeather = panel.get_view_mut().get_weather_mut();

  weather.ask(DeveloperWeatherAsk::Cycle {
    name: String::from("w_rain1"),
    is_cut: false,
  });
  weather.ask(DeveloperWeatherAsk::Cycle {
    name: String::from("w_storm1"),
    is_cut: true,
  });
  weather.ask(DeveloperWeatherAsk::Effect(Some(String::from("fx_rain"))));
  weather.ask(DeveloperWeatherAsk::Effect(None));
  weather.ask(DeveloperWeatherAsk::TimeOfDay(String::from("21:00")));
  weather.ask(DeveloperWeatherAsk::TimeFactor(10.0));
  weather.ask(DeveloperWeatherAsk::TimeFactor(37.5));
  weather.ask(DeveloperWeatherAsk::Pause(true));
  weather.ask(DeveloperWeatherAsk::Pause(false));
  weather.ask(DeveloperWeatherAsk::Step(10));

  let lines: Vec<String> = panel
    .take_asks()
    .into_iter()
    .map(|GamePanelAsk::Console(line)| line)
    .collect();

  assert_eq!(
    lines,
    [
      "set_weather w_rain1",
      "set_weather w_storm1 cut",
      "set_weather_fx fx_rain",
      "set_weather_fx",
      "game_time 21:00",
      "al_time_factor 10",
      "al_time_factor 37.5",
      "pause on",
      "pause off",
      "step 10"
    ]
  );
  assert!(panel.take_asks().is_empty(), "taken once");
}

#[test]
fn has_the_console_refuse_the_time_with_no_game_as_it_refuses_a_typed_line() {
  let mut panel: GameWeatherPanel = GameWeatherPanel::default();
  let mut store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut panels: GamePanels = GamePanels::default();
  let mut console: GameConsole = console();

  panel
    .get_view_mut()
    .get_weather_mut()
    .ask(DeveloperWeatherAsk::TimeOfDay(String::from("21:00")));

  for GamePanelAsk::Console(line) in panel.take_asks() {
    let ConsoleReply::Now(answer) =
      console.execute(&mut store, &mut panels, &mut GameWindowInput::default(), None, &line)
    else {
      panic!("'{line}' answered later");
    };

    assert!(answer.is_failed, "{answer:?}");
  }
}
