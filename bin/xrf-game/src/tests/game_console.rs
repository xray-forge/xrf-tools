use std::any::Any;
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

use log::{LevelFilter, Log, Metadata, Record};
use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};
use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleChoice, ConsoleCompletion, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_devtools::{DevtoolsPanelKind, DevtoolsWeatherPanel};
use xrf_game_loop::{
  GameLoop, LoopClock, LoopCommandLog, LoopObserver, LoopPace, LoopPauseReason, LoopSession, LoopStepper,
};
use xrf_game_movement::MovementMode;
use xrf_game_objects::ObjectId;
use xrf_game_overlay::OverlayToast;
use xrf_game_save::SaveName;
use xrf_game_settings::{GamePreset, GameSettings, GameSettingsGroup, GameSettingsStore};
use xrf_game_state::fixtures::fixture_states::{CommandCount, NEXT_LEVEL, STALKERS, next_level, player_id, state};
use xrf_game_state::{
  GameCommand, GameLoadSource, GamePauseReason, GameRules, GameSaveProof, GameState, GameStateDigest, GameTimeCommand,
  GameWorldCommand,
};
use xrf_logging::{LogFilter, LogLevels};
use xrf_math::glam::Vec3;
use xrf_testing::SnapshotFile;

use crate::console::commands::camera::game_camera_free_command::{GameCameraFreeArguments, GameCameraFreeCommand};
use crate::console::commands::camera::game_camera_pose_command::GameCameraPoseCommand;
use crate::console::commands::input::game_window_input_command::{GameWindowInputArguments, GameWindowInputCommand};
use crate::console::commands::music::game_music_set_command::GameMusicSetCommand;
use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
use crate::console::commands::pace::game_step_command::{GameStepArguments, GameStepCommand};
use crate::console::commands::play::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
use crate::console::commands::save::game_save_command::{GameSaveArguments, GameSaveCommand};
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_command::{GameSavesDeleteArguments, GameSavesDeleteCommand};
use crate::console::commands::settings::game_settings_save_command::GameSettingsSaveCommand;
use crate::console::commands::time::game_time_factor_command::{GameTimeFactorArguments, GameTimeFactorCommand};
use crate::console::commands::time::game_time_of_day_command::{GameTimeOfDayArguments, GameTimeOfDayCommand};
use crate::console::commands::weather::game_weather_fx_command::{GameWeatherFxArguments, GameWeatherFxCommand};
use crate::console::commands::weather::game_weather_set_command::{GameWeatherSetArguments, GameWeatherSetCommand};
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::flight::game_console_flights::GameConsoleFlights;
use crate::console::flight::game_console_request_id::GameConsoleRequestId;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::console::game_console::GameConsole;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_state::GameConsoleState;
use crate::input::game_action::GameAction;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_frame_times::GameFrameTimes;
use crate::run::game_flow_stage::GameFlowStage;
use crate::save::game_load_ask::GameLoadAsk;
use crate::save::game_load_outcome::GameLoadOutcome;
use crate::save::game_save_ask::GameSaveAsk;
use crate::save::game_save_delete_ask::GameSaveDeleteAsk;
use crate::save::game_save_loaded::GameSaveLoaded;
use crate::save::game_save_written::GameSaveWritten;
use crate::tests::fixtures::{
  GameScreenshotAskedFixture, StubView, console, extensions, list_menu_lines, panels, screenshot_saved, wait_line,
};
use crate::tools::devtools::commands::game_inspect_command::GameInspectCommand;
use crate::tools::devtools::commands::game_panel_command::GamePanelCommand;
use crate::tools::devtools::commands::game_tools_command::GameToolsCommand;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::draw::commands::game_draw_command::GameDrawCommand;
use crate::tools::draw::commands::game_view_debug_command::GameViewDebugCommand;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;
use crate::tools::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::tools::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::tools::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::tools::screenshot::game_screenshot_command::GameScreenshotCommand;
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tools::timing::game_main_lap::GameMainLap;
use crate::tools::timing::game_main_times::GameMainTimes;
use crate::view::game_camera_manager::GameCameraManager;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_names::GameWeatherNames;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Console and settings store lent per line, as play holds them, plus the game loop and weather when a game runs, in a
/// development run unless `is_release`.
struct Played {
  store: GameSettingsStore,
  console: GameConsole,
  game: Option<GameLoop<GameState>>,
  weather: GameWeather,
  frame_times: Mutex<GameFrameTimes>,
  window_input: GameWindowInput,
  extensions: GameExtensions,
  camera_manager: Arc<GameCameraManager>,
  alife_history: GameAlifeHistory,
  is_release: bool,
}

impl Played {
  /// Creates a store over `settings` saving to `files`, and the console with no game running.
  fn new(settings: GameSettings, files: Vec<PathBuf>) -> Self {
    Self {
      store: GameSettingsStore::new(settings, files),
      console: console(),
      game: None,
      weather: GameWeather::default(),
      frame_times: Mutex::new(GameFrameTimes::default()),
      window_input: GameWindowInput::default(),
      extensions: extensions(),
      camera_manager: Arc::new(GameCameraManager::default()),
      alife_history: GameAlifeHistory::default(),
      is_release: false,
    }
  }

  /// Creates the console over the test field stepped by a loop in `session`.
  fn running(session: LoopSession<GameState>) -> Self {
    let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
    let game: GameLoop<GameState> =
      GameLoop::start(LoopStepper::new(clock.get_step(), state()), clock, session).expect("the loop starts");

    Self {
      game: Some(game),
      ..Self::new(GameSettings::default(), Vec::new())
    }
  }

  /// Returns the open panels the lines run on.
  fn get_panels(&self) -> &GamePanels {
    panels(&self.extensions)
  }

  /// Returns the open panels the lines run on, to change.
  fn get_panels_mut(&mut self) -> &mut GamePanels {
    self
      .extensions
      .get_mut::<GamePanels>()
      .expect("the assembly inserts the panels")
  }

  /// Returns the flow stage: a game played, or the menu with none.
  fn get_flow(&self) -> GameFlowStage {
    if self.game.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    }
  }

  /// Returns the test graph's levels while a game runs, as play lends them.
  fn list_levels(&self) -> Vec<String> {
    if self.game.is_some() {
      vec![String::from("zaton"), String::from("jupiter")]
    } else {
      Vec::new()
    }
  }

  /// Runs `line` with the store and game lent, returning its reply.
  fn ask(&mut self, line: &str) -> ConsoleReply {
    let flow: GameFlowStage = self.get_flow();
    let levels: Vec<String> = self.list_levels();
    let weather: &mut GameWeather = &mut self.weather;
    let frame_times: &Mutex<GameFrameTimes> = &self.frame_times;
    let camera_manager: &Arc<GameCameraManager> = &self.camera_manager;
    let alife_history: &GameAlifeHistory = &self.alife_history;
    let game: Option<GameConsoleGame<'_>> = self.game.as_ref().map(|game_loop| GameConsoleGame {
      game_loop,
      alife_history,
      weather: GameConsoleWeather {
        weather,
        view: &StubView,
      },
      music: GameConsoleMusic { view: &StubView },
      frame_times,
      camera_manager,
    });

    self.console.execute(
      GameConsolePlay {
        settings: &mut self.store,
        window_input: &mut self.window_input,
        extensions: &mut self.extensions,
        flow,
        levels,
        is_development: !self.is_release,
      },
      game,
      line,
    )
  }

  /// Answers every screenshot asked since the last call with `answer`, as the writer would, every save as written,
  /// every load as loaded, every listing as empty and every deletion as done, and returns the screenshot kinds and
  /// places asked.
  fn answer_asks(
    &mut self,
    answer: impl Fn(GameScreenshotKind) -> GameScreenshotAnswer,
  ) -> Vec<GameScreenshotAskedFixture> {
    self
      .console
      .take_effects()
      .into_iter()
      .filter_map(|effect| match effect {
        GameConsoleEffect::Deferred(work) => {
          let any: Box<dyn Any> = work;
          let GameScreenshotAsk { kind, place, reply } = *any.downcast::<GameScreenshotAsk>().expect("a screenshot");

          reply.send(answer(kind)).expect("the line awaits it");

          Some(GameScreenshotAskedFixture { kind, place })
        }
        GameConsoleEffect::Quit
        | GameConsoleEffect::Start { .. }
        | GameConsoleEffect::Stop
        | GameConsoleEffect::JumpToLevel { .. } => None,
        GameConsoleEffect::Save(GameSaveAsk { name, reply }) => {
          let name: SaveName = name.unwrap_or_else(|| SaveName::quick(1));

          reply
            .send(Ok(GameSaveWritten {
              path: PathBuf::from(name.as_str()),
              name,
              bytes: 0,
              raw_bytes: 0,
              tick: 0,
              elapsed: Duration::ZERO,
            }))
            .expect("the line awaits it");

          None
        }
        GameConsoleEffect::ListSaves(reply) => {
          reply.send(Ok(Vec::new())).expect("the line awaits it");

          None
        }
        GameConsoleEffect::DeleteSave(GameSaveDeleteAsk { name, reply }) => {
          reply.send(Ok(name.to_string())).expect("the line awaits it");

          None
        }
        GameConsoleEffect::Load(GameLoadAsk { name, reply }) => {
          let name: SaveName = name.unwrap_or_else(|| SaveName::quick(1));

          reply
            .send(Ok(GameLoadOutcome::Loaded(GameSaveLoaded {
              name: name.to_string(),
              tick: 0,
              differences: Vec::new(),
              notes: Vec::new(),
              proof: GameSaveProof::Proven,
              backup_reason: None,
            })))
            .expect("the line awaits it");

          None
        }
      })
      .collect()
  }

  /// Completes `line` as Tab does in the drawer.
  fn complete(&mut self, line: &str) -> ConsoleCompletion {
    let flow: GameFlowStage = self.get_flow();
    let levels: Vec<String> = self.list_levels();

    self.console.complete(
      GameConsolePlay {
        settings: &mut self.store,
        window_input: &mut self.window_input,
        extensions: &mut self.extensions,
        flow,
        levels,
        is_development: !self.is_release,
      },
      line,
    )
  }

  /// Runs `line`, which answers at once.
  fn run(&mut self, line: &str) -> ConsoleAnswer {
    match self.ask(line) {
      ConsoleReply::Now(answer) => answer,
      ConsoleReply::Later(_) => panic!("'{line}' answered later"),
    }
  }

  /// Sends `command` to the running game as a console line does, answering `done` once taken.
  fn send(&mut self, command: GameCommand, done: &str) -> ConsoleReply {
    let mut effects: Vec<GameConsoleEffect> = Vec::new();
    let flow: GameFlowStage = self.get_flow();
    let levels: Vec<String> = self.list_levels();
    let state: GameConsoleState<'_> = GameConsoleState {
      settings: &mut self.store,
      window_input: &mut self.window_input,
      extensions: &mut self.extensions,
      flow,
      levels,
      is_development: !self.is_release,
      effects: &mut effects,
      log_levels: &LogLevels::new(LogFilter::without_directives()),
      game: self.game.as_ref().map(|game_loop| GameConsoleGame {
        game_loop,
        alife_history: &self.alife_history,
        weather: GameConsoleWeather {
          weather: &mut self.weather,
          view: &StubView,
        },
        music: GameConsoleMusic { view: &StubView },
        frame_times: &self.frame_times,
        camera_manager: &self.camera_manager,
      }),
    };

    state.send(command, done)
  }

  /// Reads the running loop tick between two ticks.
  fn read_tick(&self) -> u64 {
    self
      .game
      .as_ref()
      .expect("a game runs")
      .snapshot(|stepper| stepper.get_time().tick)
      .recv_timeout(WAIT)
      .expect("the loop answers")
  }
}

#[test]
fn sets_a_setting_in_the_store_which_tells_its_group_changed() {
  let mut played: Played = Played::new(GamePreset::High.get_settings(), Vec::new());
  let answer: ConsoleAnswer = played.run("view.shadows.resolution 1024");

  assert_eq!(
    answer,
    ConsoleAnswer::succeed(vec![String::from("view.shadows.resolution = 1024")])
  );
  assert_eq!(played.store.get().view.shadows.resolution, 1024);
  assert!(played.store.take_changes().has(GameSettingsGroup::View));
  assert!(played.store.take_changes().is_empty());
  assert_eq!(
    played.run("view.shadows.resolution").lines,
    vec!["view.shadows.resolution = 1024"]
  );
}

#[test]
fn leaves_a_setting_as_it_is_for_a_value_it_does_not_take() {
  let settings: GameSettings = GamePreset::High.get_settings();
  let mut played: Played = Played::new(settings.clone(), Vec::new());

  assert!(played.run("view.shadows.resolution high").is_failed);
  assert_eq!(played.store.get(), &settings);
  assert!(played.store.take_changes().is_empty());
}

#[test]
fn says_a_window_setting_waits_for_the_next_start() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("window.width 1600").lines,
    vec![
      "window.width = 1600",
      "The window takes it the next time the game starts"
    ]
  );
}

#[test]
fn completes_a_name_from_the_settings_lent_to_it() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let line: String = played.complete("input.sens").line;

  assert_eq!(line, "input.sensitivity ");
}

#[test]
fn saves_the_settings_changed_here_once_and_says_so() {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-console-save-{}", std::process::id()));
  let file: PathBuf = directory.join("settings.ltx");
  let _ = fs::remove_dir_all(&directory);
  let mut played: Played = Played::new(GamePreset::High.get_settings(), vec![file.clone()]);

  assert_eq!(
    played.run("settings save").lines,
    vec!["No setting changed since the last save"]
  );

  played.run("view.shadows.resolution 1024");

  assert_eq!(played.store.count_unsaved(), 1);
  assert_eq!(
    played.run("settings save").lines,
    vec![format!("Saved 1 setting to '{}'", file.display())]
  );
  assert_eq!(
    GameSettings::load(std::slice::from_ref(&file), None, &[])
      .view
      .shadows
      .resolution,
    1024
  );
  assert_eq!(
    played.run("settings save").lines,
    vec!["No setting changed since the last save"]
  );

  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn binds_main_and_second_keys_and_sets_the_sensitivity_through_the_store() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(played.run("bind forward Up").lines, vec!["input.bindings.forward = Up"]);
  assert_eq!(
    played.run("bind forward kW second").lines,
    vec!["input.bindings_secondary.forward = W"]
  );
  assert_eq!(
    played.run("bind forward").lines,
    vec!["input.bindings.forward = Up", "input.bindings_secondary.forward = W"]
  );
  assert_eq!(
    played.run("input.sensitivity 0.004").lines,
    vec!["input.sensitivity = 0.004"]
  );
  assert_eq!(played.run("input.sensitivity").lines, vec!["input.sensitivity = 0.004"]);
  assert!(played.store.take_changes().has(GameSettingsGroup::Input));
  assert_eq!(played.store.get().input.bindings.forward.as_deref(), Some("Up"));

  // None restores the tree's binding; unknown actions and keys are refused.
  assert_eq!(
    played.run("bind forward none").lines,
    vec!["input.bindings.forward = none"]
  );
  assert_eq!(played.store.get().input.bindings.forward, None);
  assert!(played.run("bind fly W").is_failed);
  assert!(played.run("bind forward Nowhere").is_failed);
}

#[test]
fn helps_with_and_completes_binds_actions_from_every_action_the_game_binds() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let names: Vec<&str> = GameAction::ALL.into_iter().map(GameAction::get_name).collect();
  let listed: String = format!("action: {}", names.join(", "));

  let help: ConsoleAnswer = played.run("help bind");

  assert_eq!(help.lines[1..], [listed.as_str()]);
  assert!(
    help.lines[0].starts_with("bind <action> [key|none] [second] - "),
    "{:?}",
    help.lines
  );

  let offered: Vec<String> = played
    .complete("bind ")
    .choices
    .into_iter()
    .map(|choice| choice.name)
    .collect();

  assert_eq!(offered, names, "bind's completion");

  // The help text carries no list of its own, which once left an action out.
  assert!(!played.run("help bind").lines[0].contains("forward"));
  assert!(listed.contains("screenshot"));
  assert_eq!(
    played.run("bind screenshot").lines,
    [
      "input.bindings.screenshot = none",
      "input.bindings_secondary.screenshot = none"
    ]
  );
}

#[test]
fn quits_as_an_effect_and_says_a_game_command_is_not_taken_while_no_game_runs() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("noclip"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );
  // Asked of a game that is not there, a read fails at once rather than waits.
  assert!(played.run("status").is_failed);
  assert!(played.run("alife status").is_failed);
  assert!(played.run("alife").is_failed);

  played.run("quit");

  assert!(matches!(
    played.console.take_effects().as_slice(),
    [GameConsoleEffect::Quit]
  ));
}

#[test]
fn starts_a_game_from_a_spawn_by_its_seed_or_a_clock_seed_and_stops_it_as_effects() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("start all 7"),
    ConsoleAnswer::succeed(vec![String::from(
      "Starting a new game from spawn 'all' with seed 7 at difficulty stalker"
    )])
  );
  assert!(played.run("start all").lines[0].starts_with("Starting a new game from spawn 'all' with seed "));

  played.run(&GameStopCommand::create_line(&CommandNoArguments {}).expect("the stop line"));

  assert!(matches!(
    played.console.take_effects().as_slice(),
    [
      GameConsoleEffect::Start {
        spawn,
        game: GameLoadSource::New { seed: 7, rules },
      },
      GameConsoleEffect::Start { .. },
      GameConsoleEffect::Stop,
    ] if spawn == "all" && *rules == GameRules::default()
  ));
}

/// A new game plays at the difficulty its `start` names, after a seed or alone, which passes over the seed; the
/// stalker's unless named.
#[test]
fn starts_a_game_at_the_difficulty_named_after_its_seed_or_alone() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("start all 7 veteran"),
    ConsoleAnswer::succeed(vec![String::from(
      "Starting a new game from spawn 'all' with seed 7 at difficulty veteran"
    )])
  );
  assert!(played.run("start all MASTER").lines[0].ends_with(" at difficulty master"));
  assert!(played.run("start all 7 hard").is_failed);

  let started: Vec<(u64, GameRules)> = played
    .console
    .take_effects()
    .into_iter()
    .filter_map(|effect| match effect {
      GameConsoleEffect::Start {
        game: GameLoadSource::New { seed, rules },
        ..
      } => Some((seed, rules)),
      _ => None,
    })
    .collect();

  assert_eq!(started.len(), 2, "{started:?}");
  assert_eq!(
    started[0],
    (
      7,
      GameRules {
        difficulty: Difficulty::Veteran
      }
    )
  );
  assert_eq!(started[1].1.difficulty, Difficulty::Master);
}

/// `rules difficulty` shows the running game's difficulty and sets it through the loop, which the state then plays
/// by; `rules` lists it among the rules. Neither runs with no game.
#[test]
fn shows_and_sets_the_running_games_difficulty_through_the_loop() {
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  for line in ["rules", "rules difficulty", "rules difficulty veteran"] {
    assert_eq!(
      idle.run(line),
      ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'"),
      "{line}"
    );
  }

  let mut played: Played = Played::running(LoopSession::default());

  assert_eq!(
    wait_line(&mut played.ask("rules difficulty")).lines,
    ["rules difficulty = stalker"]
  );
  assert_eq!(
    wait_line(&mut played.ask("rules difficulty veteran")),
    ConsoleAnswer::succeed(vec![String::from("rules difficulty = veteran")])
  );
  assert_eq!(
    played
      .game
      .as_ref()
      .expect("a game runs")
      .snapshot(|stepper| stepper.get_state().rules)
      .recv_timeout(WAIT)
      .expect("the loop answers"),
    GameRules {
      difficulty: Difficulty::Veteran
    }
  );
  assert_eq!(
    wait_line(&mut played.ask("rules difficulty")).lines,
    ["rules difficulty = veteran"]
  );
  assert_eq!(
    wait_line(&mut played.ask("rules")).lines,
    ["rules difficulty = veteran"]
  );
  assert!(played.run("rules difficulty hard").is_failed);
  assert!(played.run("rules dificulty").lines[0].ends_with("did you mean 'rules difficulty'?"));
}

#[test]
fn refuses_a_start_with_no_spawn_name_a_seed_that_is_no_number_or_extra_words_asking_nothing() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  for (line, refusal) in [
    // The words are refused in the model's own, a spawn's name by play.
    ("start", "start needs its spawn: start <spawn> [seed]"),
    ("start ../all", "No game was started: "),
    ("start all.spawn", "No game was started: "),
    ("start all seven", "seed is a whole number, not 'seven'"),
    ("start all -1", "seed is -1, past its bounds 0 to 9007199254740991"),
    (
      "start all 7 more",
      "'more' is no difficulty: one of novice, stalker, veteran, master",
    ),
    ("start all 7 veteran more", "'more' is past what start takes"),
  ] {
    let answer: ConsoleAnswer = played.run(line);

    assert!(answer.is_failed, "{line}");
    assert!(answer.lines.concat().starts_with(refusal), "{line}: {answer:?}");
  }

  assert!(played.console.take_effects().is_empty());
}

#[test]
fn asks_play_to_travel_to_a_level_of_its_graph_named_in_any_case() {
  let mut played: Played = Played::running(LoopSession::default());
  let moved: ConsoleAnswer = played.run("travel JUPITER");

  assert!(!moved.is_failed, "{moved:?}");
  assert_eq!(moved.lines, ["Moving to level 'jupiter'"]);
  assert!(matches!(
    played.console.take_effects().as_slice(),
    [GameConsoleEffect::JumpToLevel { level }] if level == "jupiter"
  ));

  // Completed and listed from the game's own levels, a word none is refused naming them.
  assert_eq!(played.complete("travel JU").line, "travel jupiter ");
  assert_eq!(played.run("help travel").lines[1], "level: zaton, jupiter");

  let unknown: ConsoleAnswer = played.run("travel pripyat");

  assert!(unknown.is_failed);
  assert_eq!(unknown.lines, ["'pripyat' is no level: one of zaton, jupiter"]);

  // With no game played, or one replaying its own level changes, nothing is asked.
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(1_000_000);

  let mut replaying: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  for played in [&mut replaying, &mut idle] {
    assert!(played.run("travel jupiter").is_failed);
    assert!(played.console.take_effects().is_empty());
  }

  assert_eq!(
    idle.run("travel jupiter").lines,
    ["No game is played: travel moves a game once it plays"]
  );
}

#[test]
fn shows_the_drawn_firearm_and_sends_its_verbs_suggesting_the_one_a_typo_nears() {
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    idle.run("weapon"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );

  let mut played: Played = Played::running(LoopSession::default());

  wait_frame(&played);

  // Read between two ticks, as `inventory` is.
  assert_eq!(
    wait_line(&mut played.ask("weapon")),
    ConsoleAnswer::fail("The player has no firearm drawn: take one with 'inventory wield <slot>'")
  );
  assert_eq!(
    played.run("weapon cock"),
    ConsoleAnswer::fail("'cock' is past what weapon takes")
  );
  assert_eq!(
    played.run("weapon relaod"),
    ConsoleAnswer::fail("'relaod' is past what weapon takes; did you mean 'weapon reload'?")
  );

  // Taken by the loop with no firearm drawn, as a reload key pressed then is.
  let reloaded: ConsoleAnswer = wait_line(&mut played.ask("weapon reload"));

  assert!(!reloaded.is_failed, "{reloaded:?}");
  assert_eq!(reloaded.lines, ["The weapon reloads"]);
}

#[test]
fn sends_the_inventory_verbs_for_the_player_unless_an_owner_is_named() {
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    idle.run("inventory give medkit"),
    ConsoleAnswer::fail("No game runs, so there is no player to act for")
  );
  assert_eq!(
    idle.run("inventory give medkit 40"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );
  assert_eq!(
    idle.run("inventory gve medkit"),
    ConsoleAnswer::fail("owner is a whole number, not 'gve'; did you mean 'inventory give'?")
  );
  assert_eq!(
    idle.run("inventory giev medkit"),
    ConsoleAnswer::fail("owner is a whole number, not 'giev'; did you mean 'inventory give'?"),
    "two neighbouring letters swapped are one edit"
  );

  let mut played: Played = Played::running(LoopSession::default());

  wait_frame(&played);

  let wielded: ConsoleAnswer = wait_line(&mut played.ask("inventory wield 0"));

  assert!(!wielded.is_failed, "{wielded:?}");
  assert_eq!(
    wielded.lines,
    [format!("Object {} puts everything away", player_id().get_raw())]
  );
  assert_eq!(
    played.run("inventory quick_use 5"),
    ConsoleAnswer::fail("slot is 5, past its bounds 1 to 4")
  );
}

#[test]
fn writes_each_archived_part_of_a_played_world_as_a_save_and_reads_it_back_the_same() {
  let mut played: Played = Played::running(LoopSession::default());
  let answer: ConsoleAnswer = wait_line(&mut played.ask("state_check"));

  assert!(!answer.is_failed, "{answer:?}");
  assert!(answer.lines[0].contains("the world copies in"), "{answer:?}");
  assert_eq!(answer.lines.len(), 23, "{answer:?}");
  assert!(
    answer.lines[1..]
      .iter()
      .all(|line| line.ends_with("reads back the same")),
    "{answer:?}"
  );
}

/// The name a line of `help` lists: a lone command's or a group's first word, a verb's two words under its group.
fn read_help_name(line: &str) -> Option<String> {
  let words: Vec<&str> = line.split_whitespace().collect();
  let count: usize = if line.starts_with(' ') { 2 } else { 1 };

  words.get(..count).map(|name| name.join(" "))
}

#[test]
fn lists_every_systems_commands_in_name_order_whichever_registrar_put_them_in() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let names: Vec<String> = played
    .run("help")
    .lines
    .iter()
    .filter_map(|line| read_help_name(line))
    .collect();

  assert_eq!(
    names,
    [
      "help",
      "alife",
      "alife events",
      "alife status",
      "attack",
      "bind",
      "camera",
      "camera free",
      "camera goto",
      "camera pose",
      "draw",
      "find",
      "hooks",
      "inspect",
      "inventory",
      "inventory drop",
      "inventory give",
      "inventory move",
      "inventory put",
      "inventory quick_slot",
      "inventory quick_use",
      "inventory take",
      "inventory use",
      "inventory wield",
      "load",
      "log",
      "log level",
      "menu",
      "music",
      "music list",
      "music set",
      "noclip",
      "panel",
      "patrol",
      "patrol list",
      "patrol walk",
      "pause",
      "quit",
      "rules",
      "rules difficulty",
      "save",
      "saves",
      "saves delete",
      "screenshot",
      "settings",
      "settings list",
      "settings save",
      "spawn",
      "start",
      "state_check",
      "status",
      "step",
      "stop",
      "time",
      "time factor",
      "timings",
      "timings frame",
      "timings main",
      "timings tick",
      "tools",
      "travel",
      "view",
      "view debug",
      "weapon",
      "weapon aim",
      "weapon ammo",
      "weapon fire",
      "weapon lower",
      "weapon mode_next",
      "weapon mode_prev",
      "weapon release",
      "weapon reload",
      "weather",
      "weather fx",
      "weather list",
      "weather set",
      "window_input",
      "<variable>"
    ]
  );
}

#[test]
fn lists_and_completes_the_commands_that_answer_later_as_any_other() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let help: Vec<String> = played.run("help").lines;

  assert!(
    help
      .iter()
      .any(|line| line.starts_with("status - where the game stands"))
  );
  assert!(help.iter().any(|line| line.starts_with("alife - where A-Life stands")));
  assert!(
    help
      .iter()
      .any(|line| line.starts_with("  alife status - where A-Life stands"))
  );
  assert_eq!(played.complete("alife s").line, "alife status ");
}

#[test]
fn says_the_newest_of_alifes_events_as_counted_within_the_reads_bounds() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("alife events"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );

  played = Played::running(LoopSession::default());

  assert_eq!(
    played.run("alife events"),
    ConsoleAnswer::succeed(vec![String::from("A-Life told nothing since the game began")])
  );

  for (tick, index) in [(10, 1), (10, 2), (20, 3)] {
    played.alife_history.keep(
      tick,
      AlifeEvent::Switched {
        id: ObjectId::of_index(index),
        direction: AlifeSwitchDirection::Online,
      },
    );
  }

  assert_eq!(
    played.run("alife events 2").lines,
    [
      "Tick 20: 3 switched online",
      "Tick 10: 2 switched online",
      "1 older event is kept: ask for more, as alife events <count>",
    ]
  );
  assert_eq!(played.run("alife events").lines.len(), 3, "50 unless counted");
  assert_eq!(
    played.run("alife events 201"),
    ConsoleAnswer::fail("count is 201, past its bounds 0 to 200")
  );
  assert_eq!(
    played.run("alife events many"),
    ConsoleAnswer::fail("count is a whole number, not 'many'")
  );
  assert_eq!(
    played.run("alife events 2 3"),
    ConsoleAnswer::fail("'3' is past what alife events takes")
  );
}

#[test]
fn answers_a_read_of_the_running_game_once_the_loop_read_it() {
  let mut played: Played = Played::running(LoopSession::default());
  let mut reply: ConsoleReply = played.ask("alife status");

  assert!(matches!(reply, ConsoleReply::Later(_)));

  let answer: ConsoleAnswer = wait_line(&mut reply);

  // The field's stalkers and the player, none in squads.
  assert!(!answer.is_failed, "{answer:?}");
  assert!(
    answer.lines[0].starts_with(&format!("{} objects, ", STALKERS + 1)),
    "{answer:?}"
  );
  // Then the distances, and the last update's switch and schedule, as the A-Life panel shows them.
  assert_eq!(answer.lines.len(), 4, "{answer:?}");
  assert!(answer.lines[2].starts_with("The switch "), "{answer:?}");
  assert!(answer.lines[3].starts_with("The schedule "), "{answer:?}");

  let status: ConsoleAnswer = wait_line(&mut played.ask("status"));

  assert!(status.lines[0].starts_with("Tick "), "{status:?}");
  assert_eq!(status.lines.len(), 3);
}

#[test]
fn answers_a_read_while_the_loop_is_paused() {
  let mut played: Played = Played::running(LoopSession::default());
  let game: &GameLoop<GameState> = played.game.as_ref().expect("a game runs");

  game
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  assert!(!wait_line(&mut played.ask("status")).is_failed);
}

#[test]
fn says_no_answer_came_once_the_loop_stopped_before_reading() {
  let mut played: Played = Played::running(LoopSession::default());
  let game: GameLoop<GameState> = played.game.take().expect("a game runs");
  let running: GameConsoleGame<'_> = GameConsoleGame {
    game_loop: &game,
    alife_history: &played.alife_history,
    weather: GameConsoleWeather {
      weather: &mut played.weather,
      view: &StubView,
    },
    music: GameConsoleMusic { view: &StubView },
    frame_times: &played.frame_times,
    camera_manager: &played.camera_manager,
  };
  let mut reply: ConsoleReply = played.console.execute(
    GameConsolePlay {
      settings: &mut played.store,
      window_input: &mut played.window_input,
      extensions: &mut played.extensions,
      flow: GameFlowStage::Playing,
      levels: Vec::new(),
      is_development: true,
    },
    Some(running),
    "status",
  );

  // Stopped before or after the read was taken, the reply ends: answered, or answered that none came.
  drop(game);

  let answer: ConsoleAnswer = wait_line(&mut reply);

  assert!(
    !answer.is_failed || answer == ConsoleAnswer::fail(ConsoleReply::LOST),
    "{answer:?}"
  );
}

#[test]
fn answers_a_read_asked_as_the_level_is_replaced() {
  let mut played: Played = Played::running(LoopSession::default());

  assert!(
    played
      .game
      .as_ref()
      .expect("a game runs")
      .send(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(
        next_level(Some(NEXT_LEVEL), None)
      ))))
      .is_ok()
  );

  // Read between two ticks, before the replacing one or after it, never in the middle of it.
  let answer: ConsoleAnswer = wait_line(&mut played.ask("alife status"));

  assert!(!answer.is_failed, "{answer:?}");
}

#[test]
fn says_a_movement_command_is_not_taken_while_a_recorded_session_replays() {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(30);

  let mut played: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });
  let refused: ConsoleAnswer = played.run("noclip");

  assert!(refused.is_failed);
  assert!(refused.lines[0].starts_with("Not taken: the game replays a recorded session to tick 30"));

  let deadline: Instant = Instant::now() + WAIT;

  while played.read_tick() < 30 {
    assert!(Instant::now() < deadline, "the replay never ended");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(
    wait_line(&mut played.ask("noclip")),
    ConsoleAnswer::succeed(vec![String::from("Movement switched")])
  );
}

#[test]
fn sets_the_time_factor_and_moves_the_day_forward_through_the_loop() {
  let mut played: Played = Played::running(LoopSession::default());

  assert_eq!(
    wait_line(&mut played.ask("time factor")).lines,
    vec!["time factor = 10"]
  );
  // Each answered once the tick that takes it took it.
  assert_eq!(
    wait_line(&mut played.ask("time factor 60")),
    ConsoleAnswer::succeed(vec![String::from("time factor = 60")])
  );
  assert_eq!(
    wait_line(&mut played.ask("time 22:00")),
    ConsoleAnswer::succeed(vec![String::from("Game time moves forward to 22:00")])
  );

  // Both taken in the order sent; the day runs on from 22:00 at a minute a second.
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    let time: ConsoleAnswer = wait_line(&mut played.ask("time"));

    if time.lines[0].starts_with("Game time 22:0") {
      assert!(time.lines[0].ends_with("at 60 game seconds a second"), "{time:?}");
      break;
    }

    assert!(Instant::now() < deadline, "the time never moved: {time:?}");
    std::thread::sleep(Duration::from_millis(5));
  }

  // Values it does not take are refused before anything is sent.
  assert!(played.run("time factor 0").is_failed);
  assert!(played.run("time factor fast").is_failed);
  assert!(played.run("time 25:00").is_failed);
}

#[test]
fn answers_not_taken_with_the_states_reason_once_the_tick_refused_a_command() {
  let mut played: Played = Played::running(LoopSession::default());
  let refused: ConsoleAnswer = wait_line(&mut played.send(
    GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: 0.0 })),
    "time factor = 0",
  ));

  assert_eq!(
    refused,
    ConsoleAnswer::fail("Not taken: a time factor of 0 is no number of game seconds a second above 0")
  );

  // The factor stands as it was, and one the state takes is answered done.
  assert_eq!(
    wait_line(&mut played.ask("time factor")).lines,
    vec!["time factor = 10"]
  );
  assert_eq!(
    wait_line(&mut played.send(
      GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: 6.0 })),
      "time factor = 6"
    )),
    ConsoleAnswer::succeed(vec![String::from("time factor = 6")])
  );
}

#[test]
fn hands_the_bridge_a_states_refusal_as_the_games_by_its_reason() {
  let mut played: Played = Played::running(LoopSession::default());
  let refused: ConsoleAnswer = wait_line(&mut played.send(
    GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor {
      factor: f32::INFINITY,
    })),
    "time factor = inf",
  ));
  let response: serde_json::Value =
    serde_json::to_value(crate::tools::control::game_control::GameControl::describe_console_answer("7", refused))
      .expect("JSON");
  assert_eq!(response["ok"], false);
  assert_eq!(
    response["error"],
    "Not taken: a time factor of inf is no number of game seconds a second above 0"
  );
}

#[test]
fn answers_a_command_sent_while_paused_at_once_and_one_to_a_stopped_loop_not_taken() {
  let mut played: Played = Played::running(LoopSession::default());

  wait_line(&mut played.ask("pause on"));
  wait_still(&played);

  // No tick comes to answer it while paused, so it is answered as sent, a refusal then left to the log.
  assert!(matches!(
    played.send(
      GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: -1.0 })),
      "time factor = -1"
    ),
    ConsoleReply::Now(ConsoleAnswer { ref lines, is_failed: false, .. })
      if lines[..] == ["time factor = -1", "Taken once the game steps again"]
  ));

  wait_line(&mut played.ask("pause off"));

  // Sent while running, then the loop stopped before a tick took it: the answer says so rather than waiting.
  let mut reply: ConsoleReply = played.send(GameCommand::World(GameWorldCommand::Noclip), "Movement switched");

  drop(played.game.take());

  let answer: ConsoleAnswer = wait_line(&mut reply);

  assert!(
    answer == ConsoleAnswer::succeed(vec![String::from("Movement switched")])
      || answer == ConsoleAnswer::fail("Not taken: the game loop stopped"),
    "{answer:?}"
  );
}

#[test]
fn answers_a_line_the_game_never_answers_at_its_deadline_and_shows_the_lines_after_it() {
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  // Kept, so the line's reply can still come: a live loop that hangs.
  let (_stuck, stuck_reply) = mpsc::channel::<u32>();
  let now: Instant = Instant::now();

  flights.begin(
    "status",
    ConsoleReply::later(stuck_reply, |_| ConsoleAnswer::default()),
    GameConsoleSource::Agent,
    now,
  );
  flights.begin(
    "panel",
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Panels: none open")])),
    GameConsoleSource::Drawer,
    now,
  );
  flights.settle(now + GameConsoleFlights::ANSWER_DEADLINE - Duration::from_millis(1));

  assert!(
    flights.take_shown().is_empty(),
    "the quick line waits behind the slow one"
  );

  flights.settle(now + GameConsoleFlights::ANSWER_DEADLINE);

  let late: ConsoleAnswer = ConsoleAnswer::fail("No answer came in 20 s: the game did not answer the line");

  assert_eq!(
    flights.take_shown(),
    vec![
      GameConsoleShown {
        text: String::from("status"),
        source: GameConsoleSource::Agent,
        answer: late.clone(),
      },
      GameConsoleShown {
        text: String::from("panel"),
        source: GameConsoleSource::Drawer,
        answer: ConsoleAnswer::succeed(vec![String::from("Panels: none open")]),
      },
    ]
  );
  // An agent hears the same, short of the bridge's own wait.
  assert_eq!(flights.take_answer(GameConsoleRequestId(0)), Some(late));
}

#[test]
fn lists_opens_and_shuts_the_developer_panels_whether_a_game_runs_or_not() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("panel").lines,
    vec![
      "panel graphics shut - Graphics",
      "panel alife shut - A-Life",
      "panel weather shut - Weather and time",
      "panel inspector shut - Inspector",
      "panel audio shut - Audio",
      "panel items shut - Items"
    ]
  );
  assert_eq!(played.run("panel graphics").lines, vec!["panel graphics open"]);
  assert!(played.get_panels().is_open(DevtoolsPanelKind::Graphics));
  assert_eq!(
    played.run("panel GRAPHICS").lines,
    vec!["panel graphics shut"],
    "a panel's name in any case, as consoles read a word"
  );
  assert_eq!(played.run("panel graphics on").lines, vec!["panel graphics open"]);
  assert_eq!(played.run("panel graphics on").lines, vec!["panel graphics open"]);
  assert_eq!(played.run("panel graphics off").lines, vec!["panel graphics shut"]);
  assert_eq!(
    played.run("panel frame"),
    ConsoleAnswer::fail("'frame' is no name: one of graphics, alife, weather, inspector, audio, items")
  );
  assert!(played.run("panel graphics maybe").is_failed);
  assert!(!played.get_panels().is_open(DevtoolsPanelKind::Graphics));

  // Each panel opens on its own.
  assert_eq!(played.run("panel alife on").lines, vec!["panel alife open"]);
  assert!(played.get_panels().is_open(DevtoolsPanelKind::Alife));
  assert!(!played.get_panels().is_open(DevtoolsPanelKind::Graphics));

  // A close button shuts it as play hands back what it shut.
  played.run("panel graphics on");
  played.get_panels_mut().close([DevtoolsPanelKind::Graphics]);

  assert_eq!(
    played.run("panel").lines,
    vec![
      "panel graphics shut - Graphics",
      "panel alife open - A-Life",
      "panel weather shut - Weather and time",
      "panel inspector shut - Inspector",
      "panel audio shut - Audio",
      "panel items shut - Items"
    ]
  );
}

#[test]
fn answers_that_a_tools_command_is_not_built_in_while_its_extension_is_missing() {
  let mut played: Played = Played::running(LoopSession::default());

  played.extensions = GameExtensions::default();

  for (line, command) in [
    ("panel graphics on", "panel"),
    ("tools on", "tools"),
    ("inspect 3", "inspect"),
    ("draw squads on", "draw"),
    ("view debug albedo", "view debug"),
    ("timings main", "timings main"),
  ] {
    let answer: ConsoleAnswer = played.run(line);

    assert!(answer.is_failed, "'{line}' refused");
    assert_eq!(
      answer.lines,
      [format!("'{command}' is not built in this game")],
      "'{line}'"
    );
  }

  played.extensions = extensions();

  assert!(
    !played.run("panel graphics on").is_failed,
    "each answers once its extension is in"
  );
  assert!(!played.run("timings main").is_failed);
}

#[test]
fn switches_tools_mode_on_and_off_whether_a_game_runs_or_not() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert!(!played.get_panels().is_tools());
  assert_eq!(played.run("tools").lines, ["tools on"]);
  assert!(played.get_panels().is_tools());
  assert_eq!(played.run("tools ON").lines, ["tools on"]);
  assert_eq!(played.run("tools off").lines, ["tools off"]);
  assert!(!played.get_panels().is_tools());
  assert_eq!(played.run("tools").lines, ["tools on"]);
  assert!(played.run("tools maybe").is_failed);
  assert!(played.get_panels().is_tools(), "a refusal changes nothing");
}

#[test]
fn toasts_the_answer_of_a_line_the_tools_ran_alone() {
  let now: Instant = Instant::now();
  let shown = |source: GameConsoleSource, answer: ConsoleAnswer| GameConsoleShown {
    text: String::from("render.texture_lod 9"),
    source,
    answer,
  };
  let refused: GameConsoleShown = shown(
    GameConsoleSource::Tools,
    ConsoleAnswer::fail("render.texture_lod left as it is: at most 4"),
  );

  assert_eq!(
    refused.create_toast(now),
    Some(OverlayToast {
      line: String::from("render.texture_lod left as it is: at most 4"),
      is_failed: true,
      at: now,
    })
  );
  assert_eq!(
    shown(GameConsoleSource::Tools, ConsoleAnswer::succeed(Vec::new()))
      .create_toast(now)
      .map(|toast| toast.line),
    Some(String::from("render.texture_lod 9")),
    "the line itself where the answer says nothing"
  );
  assert_eq!(
    shown(
      GameConsoleSource::Key,
      ConsoleAnswer::succeed(vec![String::from("tools on")])
    )
    .create_toast(now),
    None,
    "the tools' key's own line: the menu bar showing or going says it"
  );
  assert!(
    shown(GameConsoleSource::Key, ConsoleAnswer::fail("no"))
      .create_toast(now)
      .is_some_and(|toast| toast.is_failed),
    "unless it failed"
  );
  assert_eq!(
    shown(
      GameConsoleSource::Screenshot,
      ConsoleAnswer::succeed(screenshot_saved(GameScreenshotKind::Clean).describe())
    )
    .create_toast(now)
    .map(|toast| toast.line),
    Some(String::from("Screenshot saved: ss_2026-11-30_14-03-22_(zaton).png")),
    "the screenshot key's saved picture shows nowhere else"
  );
  assert_eq!(
    shown(GameConsoleSource::Drawer, ConsoleAnswer::fail("no")).create_toast(now),
    None
  );
  assert_eq!(
    shown(GameConsoleSource::Agent, ConsoleAnswer::fail("no")).create_toast(now),
    None
  );
}

#[test]
fn inspects_an_object_by_its_id_opening_the_inspector_and_says_who_it_is() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("inspect 3"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );
  assert!(
    !played.get_panels().is_open(DevtoolsPanelKind::Inspector),
    "nothing to inspect"
  );

  let mut played: Played = Played::running(LoopSession::default());

  assert!(played.run("inspect").is_failed);
  assert!(played.run("inspect stalker_3").is_failed);
  assert_eq!(played.get_panels().get_inspected(), None);

  let answer: ConsoleAnswer = wait_line(&mut played.ask("inspect 3"));

  assert_eq!(answer.lines, ["3 stalker_3: stalker, class AI_STL_S"]);
  assert!(played.get_panels().is_open(DevtoolsPanelKind::Inspector));
  assert_eq!(played.get_panels().get_inspected(), Some(ObjectId::of_index(3)));

  let gone: ConsoleAnswer = wait_line(&mut played.ask("inspect 9999"));

  assert!(gone.is_failed);
  assert_eq!(
    gone.lines,
    ["No object 9999: the registry holds none by that id, or let it go"]
  );
}

#[test]
fn reads_the_views_recent_frame_times_at_once_over_the_span_asked() {
  let mut played: Played = Played::running(LoopSession::default());

  assert_eq!(
    played.run("timings frame"),
    ConsoleAnswer::fail("No frame was reported over the last 5.0 s")
  );

  // Eight seconds at 20 ms a frame, the last a 50 ms hitch.
  {
    let mut frame_times: MutexGuard<'_, GameFrameTimes> = played.frame_times.lock().expect("the times");

    frame_times.push(&[20.0; 399]);
    frame_times.push(&[50.0]);
  }

  assert_eq!(
    played.run("timings frame").lines,
    vec!["248 frames over 5.0 s: median 20.0 ms, p99 20.0 ms, worst 50.0 ms (50 fps)"]
  );
  assert_eq!(
    played.run("timings frame 1").lines,
    vec!["48 frames over 1.0 s: median 20.0 ms, p99 50.0 ms, worst 50.0 ms (48 fps)"]
  );
  assert!(played.run("timings frame 0").is_failed);
  assert!(played.run("timings frame 11").is_failed);
  assert!(played.run("timings frame fast").is_failed);

  // While the tools draw anything, the reading says what, so a measured run cannot hide a forgotten overlay.
  played.run("draw switch on");
  played.run("draw squads on");
  assert_eq!(
    played.run("timings frame 1").lines,
    vec![
      "48 frames over 1.0 s: median 20.0 ms, p99 50.0 ms, worst 50.0 ms (48 fps)",
      "Drawing: squads, switch"
    ]
  );

  // A debug view in place of the normal picture is said too, and goes as the normal picture comes back.
  played.run("view debug ai_links");
  assert_eq!(
    played.run("timings frame 1").lines[1..],
    ["Drawing: squads, switch", "Debug view: ai_links"]
  );
  played.run("view debug off");
  assert_eq!(played.run("timings frame 1").lines[1..], ["Drawing: squads, switch"]);
}

#[test]
fn answers_the_loops_tick_times_by_span_as_lines_at_once() {
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    idle.run("timings tick"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );

  // Held from its start: every span named, no figure known.
  let mut held: Played = Played::running(LoopSession {
    paused_by: Some(GamePauseReason::DEVELOPER),
    ..LoopSession::default()
  });

  assert_eq!(
    held.run("timings tick").lines,
    [
      "span           last ms  mean ms  worst ms",
      "tick                 -        -         -",
      "step                 -        -         -",
      "intake               -        -         -",
      "think                -        -         -",
      "interact             -        -         -",
      "obstacles            -        -         -",
      "movement             -        -         -",
      "weapons              -        -         -",
      "ballistics           -        -         -",
      "effects              -        -         -",
      "uses                 -        -         -",
      "health               -        -         -",
      "death                -        -         -",
      "vitals               -        -         -",
      "sound                -        -         -",
      "patrol               -        -         -",
      "formation            -        -         -",
      "navigation           -        -         -",
      "locomotion           -        -         -",
      "physics step         -        -         -",
      "game time            -        -         -",
      "alife                -        -         -",
      "read ahead           -        -         -",
      "animation            -        -         -",
      "body                 -        -         -",
      "script update        -        -         -",
      "publish              -        -         -",
      "frame                -        -         -",
      "models               -        -         -",
      "lateness             -        -         -",
      "No second of ticks has run yet: means, worsts and late ticks come once one has",
    ]
  );

  // Running, once a second of ticks ran: a figure in every cell, and what the window covered.
  let mut played: Played = Played::running(LoopSession::default());
  let deadline: Instant = Instant::now() + WAIT;
  let game: &GameLoop<GameState> = played.game.as_ref().expect("a game runs");

  while game.get_snapshots().get_timings().window.is_none() {
    assert!(Instant::now() < deadline, "no second of ticks ended");
    std::thread::sleep(Duration::from_millis(20));
  }

  let answer: ConsoleAnswer = played.run("timings tick");

  assert!(!answer.is_failed);
  assert_eq!(answer.lines.len(), 32, "{:?}", answer.lines);
  assert!(
    answer.lines[1..31].iter().all(|line| !line.contains(" -")),
    "{:?}",
    answer.lines
  );
  assert!(
    answer.lines[31].starts_with("Over the last 100 ticks, ")
      && answer.lines[31].ends_with(" began more than a tick (10.0 ms) late"),
    "{}",
    answer.lines[31]
  );
}

#[test]
fn answers_the_main_threads_times_at_once_with_no_game_and_with_one() {
  let untimed: [&str; 12] = [
    "part           last ms  mean ms  worst ms  per s",
    "iteration            -        -         -      -",
    "events               -        -         -",
    "flow                 -        -         -",
    "console              -        -         -",
    "layers update        -        -         -",
    "draw                 -        -         -",
    "build                -        -         -      -",
    "game side            -        -         -",
    "egui run             -        -         -",
    "tessellation         -        -         -",
    "No second has run yet: means, worsts and rates come once one has",
  ];
  let mut idle: Played = Played::new(GameSettings::default(), Vec::new());

  // The main thread runs while the level opens, so its times answer with no game.
  assert_eq!(idle.run("timings main").lines, untimed);

  let mut running: Played = Played::running(LoopSession::default());

  assert_eq!(
    running.run("timings main").lines,
    untimed,
    "a game adds nothing to them"
  );

  // One iteration timed: its latest stands at once, its mean and rate once a second ran.
  let mut lap: GameMainLap = GameMainLap::begin(Instant::now());

  lap.end_wait();
  running
    .extensions
    .get_mut::<GameMainTimes>()
    .expect("the assembly inserts the main thread times")
    .record_iteration(&lap);

  let answer: ConsoleAnswer = running.run("timings main");
  let cells: Vec<&str> = answer.lines[1].split_whitespace().collect();

  assert!(!answer.is_failed);
  assert_eq!(cells[0], "iteration");
  assert!(cells[1].parse::<f64>().is_ok(), "{cells:?}");
  assert_eq!(cells[2..], ["-", "-", "-"]);
}

/// Thread time reads belong to presentation, so a recorded session takes no command from them.
#[test]
fn reads_the_threads_times_sending_a_recorded_session_nothing() {
  let seen: Arc<AtomicUsize> = Arc::default();
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(CommandCount(Arc::clone(&seen)))),
    ..LoopSession::default()
  });
  let tick: u64 = played.read_tick();

  for _ in 0..3 {
    assert!(!played.run("timings main").is_failed);
    assert!(!played.run("timings tick").is_failed);
  }

  let deadline: Instant = Instant::now() + WAIT;

  // Some ticks pass, each seen by the observer a recording writes through.
  while played.read_tick() < tick + 5 {
    assert!(Instant::now() < deadline, "the loop never stepped");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(seen.load(Ordering::Relaxed), 0, "no command reached the loop");
}

/// Reading loop tick times, by the console or the status, moves no tick and changes nothing the state digest covers.
#[test]
fn reads_the_tick_times_without_moving_the_state() {
  let mut played: Played = Played::running(LoopSession {
    paused_by: Some(GamePauseReason::DEVELOPER),
    ..LoopSession::default()
  });
  let digest = |played: &Played| {
    played
      .game
      .as_ref()
      .expect("a game runs")
      .snapshot(|stepper| GameStateDigest::of(stepper.get_time().tick, stepper.get_state()))
      .recv_timeout(WAIT)
      .expect("the loop answers")
  };
  let before: GameStateDigest = digest(&played);
  let tick: u64 = played.read_tick();

  for _ in 0..3 {
    assert!(!played.run("timings tick").is_failed);
    assert!(!played.run("timings main").is_failed);
    assert!(!wait_line(&mut played.ask("status")).is_failed);
  }

  assert_eq!(played.read_tick(), tick);
  assert_eq!(digest(&played), before);
}

#[test]
fn lists_and_shows_the_debug_views_whether_a_game_runs_or_not_refusing_a_view_not_listed() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let listed: Vec<String> = played.run("view debug").lines;

  assert_eq!(listed.len(), GameDebugView::ALL.len());
  assert!(listed[0].starts_with("off (shown) - the finished frame"));
  assert!(listed[1].starts_with(
    "ai_links - each AI map node over its cell by how many of its four neighbours it lacks: green none, yellow one, \
     orange two, red three, dark red all four"
  ));
  assert!(
    played.run("view debug AI_LINKS").lines[0].starts_with("Showing ai_links: "),
    "a view's name in any case, as consoles read a word"
  );
  assert!(played.run("view debug ai_links").lines[0].starts_with("Showing ai_links: "));
  assert_eq!(played.get_panels().get_debug_view(), GameDebugView::AiLinks);
  assert!(played.run("view debug").lines[1].starts_with("ai_links (shown) - "));
  assert_eq!(
    played.run("view debug wireframe"),
    ConsoleAnswer::fail(format!(
      "'wireframe' is no view: one of {}",
      GameDebugView::ALL.map(GameDebugView::get_name).join(", ")
    ))
  );
  assert!(played.run("view debug albedo now").is_failed);
  assert_eq!(
    played.get_panels().get_debug_view(),
    GameDebugView::AiLinks,
    "a refused line changes nothing"
  );
  assert_eq!(
    played.run("view debug off").lines,
    ["Debug view off: the finished frame, every pass applied"],
    "the normal picture answers as the view going back to it"
  );
  assert_eq!(played.get_panels().get_debug_view(), GameDebugView::Final);
}

#[test]
fn lists_and_switches_the_drawings_whether_a_game_runs_or_not_refusing_a_kind_not_listed() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let listed: Vec<String> = played.run("draw").lines;

  assert_eq!(listed.len(), GameDrawKind::ALL.len());
  assert!(listed[0].starts_with("draw squads off - a magenta point at each squad"));
  assert!(
    listed.iter().all(|line| line.contains(" off - ")),
    "nothing drawn at start"
  );
  assert_eq!(played.run("draw squads").lines, ["draw squads on"]);
  assert_eq!(
    played.run("draw SQUADS").lines,
    ["draw squads off"],
    "a kind's name in any case, as consoles read a word"
  );
  assert_eq!(played.run("draw smarts on").lines, ["draw smarts on"]);
  assert_eq!(played.run("draw smarts on").lines, ["draw smarts on"]);
  assert_eq!(played.run("draw graph off").lines, ["draw graph off"]);
  assert_eq!(
    played
      .get_panels()
      .get_drawn()
      .iter()
      .copied()
      .collect::<Vec<GameDrawKind>>(),
    [GameDrawKind::Smarts]
  );
  assert!(played.run("draw").lines[1].starts_with("draw smarts on - "));
  assert_eq!(
    played.run("draw labels"),
    ConsoleAnswer::fail("'labels' is no kind: one of squads, smarts, switch, graph, volumes, ladders")
  );
  assert_eq!(
    played.run("draw smarts maybe"),
    ConsoleAnswer::fail("'maybe' is neither on nor off")
  );
  assert!(played.run("draw smarts off now").is_failed);
  assert_eq!(
    played
      .get_panels()
      .get_drawn()
      .iter()
      .copied()
      .collect::<Vec<GameDrawKind>>(),
    [GameDrawKind::Smarts],
    "a refused line changes nothing"
  );
}

#[test]
fn says_a_time_or_rules_command_is_not_taken_while_a_recorded_session_replays() {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(1_000_000);

  let mut played: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  for line in ["time factor 3", "time 22:00", "rules difficulty veteran"] {
    let refused: ConsoleAnswer = played.run(line);

    assert!(refused.is_failed, "{refused:?}");
    assert!(
      refused.lines[0].starts_with("Not taken: the game replays"),
      "{refused:?}"
    );
  }

  // A read is no change, so it answers while the replay plays.
  assert!(!wait_line(&mut played.ask("time")).is_failed);
  assert_eq!(
    wait_line(&mut played.ask("rules difficulty")).lines,
    ["rules difficulty = stalker"]
  );
}

#[test]
fn shows_lines_in_the_order_entered_and_hands_an_agent_its_answer_as_it_comes() {
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  let (slow, slow_reply) = mpsc::channel::<u32>();
  let (agent, agent_reply) = mpsc::channel::<u32>();
  let describe = |number: u32| ConsoleAnswer::succeed(vec![format!("{number} came")]);
  let now: Instant = Instant::now();

  flights.begin(
    "slow",
    ConsoleReply::later(slow_reply, describe),
    GameConsoleSource::Drawer,
    now,
  );

  let quick: GameConsoleRequestId = flights.begin(
    "quick",
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("at once")])),
    GameConsoleSource::Agent,
    now,
  );
  let later: GameConsoleRequestId = flights.begin(
    "agent",
    ConsoleReply::later(agent_reply, describe),
    GameConsoleSource::Agent,
    now,
  );

  // The quick line waits behind the slow one in the drawer, but its agent has its answer already, once.
  assert!(flights.take_shown().is_empty());
  assert_eq!(
    flights.take_answer(quick),
    Some(ConsoleAnswer::succeed(vec![String::from("at once")]))
  );
  assert_eq!(flights.take_answer(quick), None);

  agent.send(9).expect("awaited");
  flights.settle(now);

  assert_eq!(
    flights.take_answer(later),
    Some(ConsoleAnswer::succeed(vec![String::from("9 came")]))
  );
  assert!(flights.take_shown().is_empty());

  // A reply that can never come answers so, and lets every line behind it show.
  drop(slow);
  flights.settle(now);

  let shown = |text: &str, source: GameConsoleSource, answer: ConsoleAnswer| GameConsoleShown {
    text: String::from(text),
    source,
    answer,
  };

  assert_eq!(
    flights.take_shown(),
    vec![
      shown(
        "slow",
        GameConsoleSource::Drawer,
        ConsoleAnswer::fail(ConsoleReply::LOST)
      ),
      shown(
        "quick",
        GameConsoleSource::Agent,
        ConsoleAnswer::succeed(vec![String::from("at once")])
      ),
      shown(
        "agent",
        GameConsoleSource::Agent,
        ConsoleAnswer::succeed(vec![String::from("9 came")])
      ),
    ]
  );
}

/// Logger keeping records as `target: message` for tests, installed once per process.
struct KeptLog(Mutex<Vec<String>>);

impl KeptLog {
  /// Installs the logger when none is installed, letting debug records through, and returns it.
  fn install() -> &'static Self {
    // Another test may have installed it first; either way it is this one.
    let _ = log::set_logger(&KEPT_LOG);
    log::set_max_level(LevelFilter::Debug);

    &KEPT_LOG
  }

  /// Returns the kept records containing `part`.
  fn find(&self, part: &str) -> Vec<String> {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .filter(|record| record.contains(part))
      .cloned()
      .collect()
  }
}

impl Log for KeptLog {
  fn enabled(&self, _: &Metadata<'_>) -> bool {
    true
  }

  fn log(&self, record: &Record<'_>) {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(format!("{}: {}", record.target(), record.args()));
  }

  fn flush(&self) {}
}

static KEPT_LOG: KeptLog = KeptLog(Mutex::new(Vec::new()));

#[test]
fn logs_each_line_run_once_with_who_ran_it_and_not_its_answer() {
  let log: &KeptLog = KeptLog::install();
  let mut flights: GameConsoleFlights = GameConsoleFlights::default();
  let answer = || ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("an answer kept unlogged")]));
  let now: Instant = Instant::now();

  flights.begin("pause on 4f1c", answer(), GameConsoleSource::Key, now);
  flights.begin("step 7 4f1c", answer(), GameConsoleSource::Agent, now);
  flights.begin("tools on 4f1c", answer(), GameConsoleSource::Tools, now);
  flights.begin(
    &format!("panel {} 4f1c", "x".repeat(2_000)),
    answer(),
    GameConsoleSource::Drawer,
    now,
  );

  let logged: Vec<String> = log.find("4f1c");

  assert_eq!(
    logged[..3],
    [
      "xrf_game::console::line: Console line from a key: pause on 4f1c",
      "xrf_game::console::line: Console line from the bridge: step 7 4f1c",
      "xrf_game::console::line: Console line from the tools: tools on 4f1c",
    ]
  );
  assert!(log.find("an answer kept unlogged").is_empty());

  // A long line is logged cut to its first thousand characters, its tail and the mark beyond them dropped.
  assert_eq!(logged.len(), 3);
  assert_eq!(
    log
      .find("Console line from the drawer: panel xxx")
      .first()
      .map(String::len),
    Some("xrf_game::console::line: Console line from the drawer: panel ".len() + 994 + " ...".len())
  );
}

/// Returns the published pace of the running loop.
fn read_pace(played: &Played) -> LoopPace {
  played.game.as_ref().expect("a game runs").get_snapshots().get_pace()
}

/// Waits until the running loop stands still and returns its tick.
fn wait_still(played: &Played) -> u64 {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let LoopPace::Paused { tick, .. } = read_pace(played) {
      return tick;
    }

    assert!(Instant::now() < deadline, "the loop never stood still");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn pause_switches_the_developer_hold() {
  let mut stopped: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    stopped.run("pause"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );

  let mut played: Played = Played::running(LoopSession::default());
  let paused: ConsoleAnswer = wait_line(&mut played.ask("pause"));
  let tick: u64 = played.read_tick();

  assert_eq!(paused.lines, [format!("Paused at tick {tick}")]);
  assert!(read_pace(&played).is_held_by(GamePauseReason::DEVELOPER));
  assert_eq!(wait_line(&mut played.ask("pause")).lines, ["Running"]);
  assert!(read_pace(&played).is_running());

  for _ in 0..2 {
    assert!(wait_line(&mut played.ask("pause ON")).lines[0].starts_with("Paused at tick "));
  }

  assert_eq!(wait_line(&mut played.ask("pause off")).lines, ["Running"]);
  assert!(played.run("pause maybe").is_failed);
  assert!(read_pace(&played).is_running(), "a refusal changes nothing");
}

#[test]
fn step_answers_the_tick_it_pauses_at() {
  let mut played: Played = Played::running(LoopSession::default());

  wait_line(&mut played.ask("pause on"));

  let from: u64 = wait_still(&played);

  assert_eq!(
    wait_line(&mut played.ask("step 10")).lines,
    [format!("Steps 10 ticks from tick {from}, pausing at {}", from + 10)]
  );
  assert_eq!(wait_still(&played), from + 10);
  assert_eq!(
    wait_line(&mut played.ask("step")).lines,
    [format!(
      "Steps 1 tick from tick {}, pausing at {}",
      from + 10,
      from + 11
    )]
  );
  assert_eq!(wait_still(&played), from + 11);

  // Counts it does not take are refused before the loop is asked anything, however large.
  for (line, refusal) in [
    ("step 0", "ticks is 0, past its bounds 1 to 360000"),
    ("step 360001", "ticks is 360001, past its bounds 1 to 360000"),
    (
      "step 999999999999",
      "ticks is 999999999999, past its bounds 1 to 360000",
    ),
    (
      "step 99999999999999999999999999",
      "ticks is 99999999999999999999999999, past its bounds 1 to 360000",
    ),
    ("step -3", "ticks is -3, past its bounds 1 to 360000"),
    ("step fast", "ticks is a whole number, not 'fast'"),
  ] {
    assert_eq!(played.run(line), ConsoleAnswer::fail(refusal), "{line}");
  }

  assert_eq!(wait_still(&played), from + 11);
}

#[test]
fn refuses_the_pace_and_time_lines_it_does_not_take_in_the_models_words_before_anything_runs() {
  let mut played: Played = Played::running(LoopSession::default());

  for (line, refusal) in [
    ("pause maybe", "'maybe' is neither on nor off"),
    ("pause On Now", "'Now' is past what pause takes"),
    ("step 1 2", "'2' is past what step takes"),
    ("time factor 0", "factor is 0, past its bound above 0"),
    ("time factor -1", "factor is -1, past its bound above 0"),
    ("time factor inf", "factor is a finite number, not 'inf'"),
    ("time factor 1e39", "factor is a number an f32 holds, not '1e39'"),
    ("time factor 6 fast", "'fast' is past what time factor takes"),
    // A word that is no verb is the time of day, refused as one; a mistyped verb is refused naming the nearest verb.
    ("time 25:00", "'25:00' is no time of day: give hh:mm, as 22:00"),
    ("time noon", "'noon' is no time of day: give hh:mm, as 22:00"),
    (
      "time faktor 3",
      "'3' is past what time takes; did you mean 'time factor'?",
    ),
    ("time 22 00", "'00' is past what time takes"),
  ] {
    assert_eq!(played.run(line), ConsoleAnswer::fail(refusal), "{line}");
  }

  assert!(read_pace(&played).is_running(), "a refusal changes nothing");
  assert_eq!(
    wait_line(&mut played.ask("time factor")).lines,
    vec!["time factor = 10"]
  );
}

#[test]
fn pause_during_a_step_stops_it_where_it_stands_and_pause_off_ends_it_running() {
  let mut played: Played = Played::running(LoopSession::default());

  for line in ["pause", "pause on"] {
    let until: u64 = played.read_tick() + 100_000;

    wait_line(&mut played.ask("step 100000"));

    let paused: ConsoleAnswer = wait_line(&mut played.ask(line));
    let tick: u64 = wait_still(&played);

    assert!(
      paused.lines[0].starts_with("Step to tick "),
      "{line}: {:?}",
      paused.lines
    );
    assert_eq!(
      paused.lines[0].split(": ").nth(1),
      Some(format!("paused at tick {tick}").as_str())
    );
    assert!(tick < until);
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(played.read_tick(), tick, "{line} held the game where it stood");
  }

  wait_line(&mut played.ask("step 100000"));

  let resumed: ConsoleAnswer = wait_line(&mut played.ask("pause off"));

  assert!(resumed.lines[0].ends_with(" ended: running"), "{:?}", resumed.lines);
  assert!(read_pace(&played).is_running());
}

#[test]
fn takes_every_line_the_tools_keys_and_panels_build_none_refused_for_how_it_is_written() {
  let mut played: Played = Played::running(LoopSession::default());

  played.weather = GameWeather::new(GameWeatherNames {
    offered: vec![String::from("w_clear1")],
    start: Some(String::from("w_clear1")),
    cycles: vec![String::from("w_clear1")],
    effects: vec![String::from("fx_surge_day_3")],
  });
  wait_frame(&played);

  let switches: [Option<bool>; 3] = [Some(true), Some(false), None];
  let mut lines: Vec<String> = switches
    .into_iter()
    .map(|switch| GamePauseCommand::create_line(&GamePauseArguments { switch }))
    .chain(
      DevtoolsWeatherPanel::STEPS.map(|ticks| GameStepCommand::create_line(&GameStepArguments { ticks: Some(ticks) })),
    )
    .chain(switches.map(|switch| GameMenuCommand::create_line(&GameMenuArguments { switch })))
    .map(|line| line.expect("a pace or menu line in its bounds"))
    .chain(list_menu_lines())
    .chain(
      [
        GameSaveCommand::create_line(&GameSaveArguments {
          name: Some(String::from("menu test")),
        }),
        GameLoadCommand::create_line(&GameLoadArguments {
          name: Some(String::from("menu test")),
        }),
        GameSavesDeleteCommand::create_line(&GameSavesDeleteArguments {
          name: String::from("menu test"),
        }),
        GameSavesCommand::create_line(&CommandNoArguments {}),
        GameSettingsSaveCommand::create_line(&CommandNoArguments {}),
        GameQuitCommand::create_line(&CommandNoArguments {}),
      ]
      .map(|line| line.expect("a save, settings or quit line in its bounds")),
    )
    .collect();

  for is_on in [true, false] {
    lines.extend(
      DevtoolsPanelKind::ALL
        .map(|kind| GamePanelCommand::create_switch_line(kind, is_on).expect("a panel line in its bounds")),
    );
    lines.extend(
      GameDrawKind::ALL
        .map(|kind| GameDrawCommand::create_switch_line(kind, is_on).expect("a draw line in its bounds")),
    );
    lines.extend(
      [
        GameToolsCommand::create_switch_line(is_on),
        GameCameraFreeCommand::create_line(&GameCameraFreeArguments { switch: Some(is_on) }),
        GameWindowInputCommand::create_line(&GameWindowInputArguments { switch: Some(!is_on) }),
        GameWeatherSetCommand::create_line(&GameWeatherSetArguments {
          cycle: String::from("w_clear1"),
          cut: is_on,
        }),
      ]
      .map(|line| line.expect("a tools, camera, window input or weather line in its bounds")),
    );
  }

  lines.extend(
    GameDebugView::ALL.map(|view| GameViewDebugCommand::create_view_line(view).expect("a view line in its bounds")),
  );
  lines.extend(
    GameScreenshotKind::ALL
      .map(|kind| GameScreenshotCommand::create_kind_line(kind).expect("a screenshot line in its bounds")),
  );
  lines.extend([
    GameInspectCommand::create_object_line(player_id()).expect("an inspect line in its bounds"),
    GameWeatherFxCommand::create_line(&GameWeatherFxArguments {
      effect: Some(String::from("fx_surge_day_3")),
    })
    .expect("an effect line in its bounds"),
    GameWeatherFxCommand::create_line(&GameWeatherFxArguments { effect: None }).expect("a stop line in its bounds"),
    GameTimeOfDayCommand::create_line(&GameTimeOfDayArguments {
      time: Some(String::from("09:00")),
    })
    .expect("a time line in its bounds"),
    GameTimeFactorCommand::create_line(&GameTimeFactorArguments { factor: Some(10.0) })
      .expect("a factor line in its bounds"),
    GameMusicSetCommand::create_track_line(Some("zaton_2")).expect("a track line in its bounds"),
    GameMusicSetCommand::create_track_line(None).expect("an auto line in its bounds"),
  ]);

  // The music needs a level's sounds the tests do not read: refused for that alone, never for the line.
  let unread: [&str; 2] = [GameConsoleMusic::NO_LEVEL, GameConsoleMusic::NOT_READ];

  for line in lines {
    let mut reply: ConsoleReply = played.ask(&line);

    // A screenshot's line answers once the writer saved it, as it does here.
    played.answer_asks(|kind| Ok(screenshot_saved(kind)));

    let answer: ConsoleAnswer = wait_line(&mut reply);

    assert!(
      !answer.is_failed || unread.contains(&answer.lines[0].as_str()),
      "'{line}' was refused: {:?}",
      answer.lines
    );
  }
}

#[test]
fn takes_every_value_completion_offers_past_a_commands_name() {
  let mut played: Played = Played::running(LoopSession::default());

  wait_frame(&played);

  // Every command, as completion offers the names each letter starts.
  let names: Vec<String> = ('a'..='z')
    .flat_map(|letter| played.complete(&letter.to_string()).choices)
    .filter(|choice| !choice.is_group())
    .map(|choice| choice.name)
    .collect();
  let mut lines: Vec<String> = Vec::new();

  for name in names {
    let mut pending: Vec<String> = vec![format!("{name} ")];

    // Each line completion offers, word by word, to the last word a list gives.
    while let Some(line) = pending.pop() {
      let choices: Vec<ConsoleChoice> = played.complete(&line).choices;

      if choices.is_empty() {
        lines.extend((line.trim() != name).then_some(line));
      } else {
        pending.extend(choices.into_iter().map(|choice| choice.line));
      }
    }
  }

  // draw's 6 kinds by 2, view debug's 32, panel's 6 by 2, screenshot's 2, 5 switches' 2 each, bind's 33 actions,
  // which show the action's keys, travel's 2 levels of the game played, rules difficulty's 4, and the 36 verbs of the
  // alife, camera, inventory, log, music, patrol, saves, settings, time, timings, weapon and weather groups.
  assert_eq!(lines.len(), 12 + 32 + 12 + 2 + 5 * 2 + 33 + 2 + 4 + 36, "{lines:?}");
  // A second of frames for `timings frame` to read.
  played.frame_times.lock().expect("the times").push(&[20.0; 50]);

  for line in lines {
    let mut reply: ConsoleReply = played.ask(&line);

    played.answer_asks(|kind| Ok(screenshot_saved(kind)));

    let answer: ConsoleAnswer = wait_line(&mut reply);

    // A verb is taken as offered; one whose word no list gives (a save's name, a cycle, a track, a creature) asks for
    // it, as `<verb> needs its <argument>: <usage>`, and the music needs a level's sounds the tests do not read.
    let asked: String = format!("{} needs its ", line.trim());

    assert!(
      !answer.is_failed
        || answer.lines[0].starts_with(&asked)
        || [GameConsoleMusic::NO_LEVEL, GameConsoleMusic::NOT_READ].contains(&answer.lines[0].as_str()),
      "'{line}' was refused: {:?}",
      answer.lines
    );
  }
}

#[test]
fn helps_with_a_command_by_the_lists_its_words_take_and_with_a_setting_by_what_it_takes() {
  let mut played: Played = Played::new(GamePreset::High.get_settings(), Vec::new());
  let draw: ConsoleAnswer = played.run("help draw");

  assert!(draw.lines[0].starts_with("draw [kind] [on|off] - lists what the view can draw"));
  assert_eq!(
    draw.lines[1..],
    [
      "kind: squads, smarts, switch, graph, volumes, ladders",
      "switch: on, off"
    ]
  );
  assert!(
    played.run("help view debug").lines[1].starts_with("view: off, ai_links, ai_high_cover, ai_low_cover, albedo,")
  );

  let texture_lod: ConsoleAnswer = played.run("help render.texture_lod");

  assert_eq!(texture_lod.lines[1..], ["a whole number, held from 0 to 4"]);
  assert_eq!(
    played.run("help window.mode").lines[1..],
    [
      "one of windowed, fullscreen",
      "The window takes it the next time the game starts"
    ]
  );
  assert!(played.run("help nosuch").is_failed);
}

/// A release run's `help` lists every command a development run's does, each development one marked and no other, as
/// Source lists a cheat with `sv_cheats` off; it runs none of them, from a line or from an exposed call's values, in the
/// menu as in a game, and runs the release ones as any run does.
#[test]
fn lists_every_command_in_a_release_runs_help_marking_the_development_ones_and_runs_none_of_them() {
  let mut development: Played = Played::new(GameSettings::default(), Vec::new());
  let mut release: Played = Played {
    is_release: true,
    ..Played::new(GameSettings::default(), Vec::new())
  };
  let listed: Vec<String> = development.run("help").lines;
  let marked: Vec<String> = release.run("help").lines;
  let mut count: usize = 0;

  assert_eq!(marked.len(), listed.len(), "every command is listed");

  for (line, shown) in listed.iter().zip(&marked) {
    let name: String = read_help_name(line).expect("a help line names something");
    let expected: String = match development.console.find_availability(&name) {
      Some(CommandAvailability::Development) => {
        count += 1;

        line.replacen(" - ", " (development) - ", 1)
      }
      _ => line.clone(),
    };

    assert_eq!(*shown, expected, "{name}");
  }

  assert!(count > 0, "development commands are marked");
  assert_eq!(
    release.run("help noclip").lines,
    [
      "noclip (development) - switches between walking and flying through everything",
      "'noclip' is a development command; this run started without --development"
    ]
  );
  assert_eq!(
    release.run("help quit").lines,
    development.run("help quit").lines,
    "a release command's help is a development run's"
  );

  // A line its words would refuse is refused as a development one, its words never read.
  for (line, name) in [
    ("noclip", "noclip"),
    ("inventory give medkit", "inventory give"),
    ("inventory give", "inventory give"),
    ("step 3", "step"),
  ] {
    assert_eq!(
      release.run(line),
      ConsoleAnswer::fail(format!(
        "'{name}' is a development command; this run started without --development"
      )),
      "{line}"
    );
  }

  let values: CommandValues = CommandValues::read_json(
    &GameCameraPoseCommand::signature(),
    &serde_json::json!({ "position": [1, 2, 3] }),
  )
  .expect("the pose's values read");
  let reply: ConsoleReply = release.console.execute_values(
    GameConsolePlay {
      settings: &mut release.store,
      window_input: &mut release.window_input,
      extensions: &mut release.extensions,
      flow: GameFlowStage::Menu,
      levels: Vec::new(),
      is_development: false,
    },
    None,
    "camera pose",
    &values,
  );
  let ConsoleReply::Now(answer) = reply else {
    panic!("refused at once");
  };

  assert_eq!(
    answer,
    ConsoleAnswer::fail("'camera pose' is a development command; this run started without --development"),
    "an exposed call is held as its line is"
  );
  assert_eq!(
    release.run("pause"),
    ConsoleAnswer::fail(GameConsoleState::NO_GAME),
    "a release command runs, here to say no game runs"
  );

  let mut playing: Played = Played {
    is_release: true,
    ..Played::running(LoopSession::default())
  };

  assert_eq!(
    playing.run("noclip"),
    ConsoleAnswer::fail("'noclip' is a development command; this run started without --development"),
    "a game played is held as the menu is"
  );
}

#[test]
fn keeps_help_and_help_of_every_group_command_and_settings_group_it_lists_as_their_snapshot() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let commands: Vec<String> = played
    .run("help")
    .lines
    .iter()
    .filter_map(|line| read_help_name(line))
    .filter(|name| name != "<variable>")
    .collect();
  let groups: BTreeSet<String> = played
    .run("settings list")
    .lines
    .iter()
    .filter_map(|line| line.split_once(" = ").and_then(|(name, _)| name.split_once('.')))
    .map(|(group, _)| String::from(group))
    .collect();
  let mut snapshot: Vec<String> = Vec::new();

  for asked in [String::from("help")]
    .into_iter()
    .chain(commands.iter().chain(&groups).map(|name| format!("help {name}")))
  {
    let answer: ConsoleAnswer = played.run(&asked);

    snapshot.push(format!("> {asked}{}", if answer.is_failed { " (refused)" } else { "" }));
    snapshot.extend(answer.lines);
    snapshot.push(String::new());
  }

  SnapshotFile::new(
    concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/snapshots/console_help.txt"),
    snapshot.join("\n"),
  )
  .keep();
}

#[test]
fn menu_holds_the_game_under_its_own_reason_leaving_the_developer_pause_alone() {
  let mut played: Played = Played::running(LoopSession::default());
  let opened: ConsoleAnswer = wait_line(&mut played.ask("menu"));

  assert_eq!(opened.lines[0], "Menu open");
  assert!(opened.lines[1].starts_with("Paused at tick "), "{opened:?}");
  assert!(read_pace(&played).is_held_by(GamePauseReason::MENU));
  assert!(!read_pace(&played).is_held_by(GamePauseReason::DEVELOPER));

  // The developer pause stands on its own: closing the menu leaves it holding, and `pause` never opens a menu.
  wait_line(&mut played.ask("pause on"));

  assert_eq!(
    wait_line(&mut played.ask("menu")).lines,
    ["Menu closed", "Still paused by: developer"]
  );
  assert!(!read_pace(&played).is_held_by(GamePauseReason::MENU));
  assert_eq!(wait_line(&mut played.ask("pause off")).lines, ["Running"]);

  wait_line(&mut played.ask("menu on"));

  assert_eq!(wait_line(&mut played.ask("menu off")).lines, ["Menu closed", "Running"]);
  assert!(played.run("menu maybe").is_failed);
}

#[test]
fn menu_with_no_game_shows_already_and_refuses_to_close() {
  let mut stopped: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    stopped.run("menu"),
    ConsoleAnswer::succeed(vec![String::from("The menu shows: no game runs")])
  );
  assert_eq!(
    stopped.run("menu on"),
    ConsoleAnswer::succeed(vec![String::from("The menu shows: no game runs")])
  );
  assert!(stopped.run("menu off").is_failed);
}

#[test]
fn pause_off_names_who_still_holds() {
  let mut played: Played = Played::running(LoopSession::default());

  played
    .game
    .as_ref()
    .expect("a game runs")
    .pause(LoopPauseReason::new("menu"))
    .recv_timeout(WAIT)
    .expect("the loop takes the hold");
  wait_line(&mut played.ask("pause on"));

  assert_eq!(wait_line(&mut played.ask("pause off")).lines, ["Still paused by: menu"]);
  assert!(read_pace(&played).is_paused());
}

#[test]
fn a_command_sent_while_paused_says_when_it_is_taken() {
  let mut played: Played = Played::running(LoopSession::default());

  wait_line(&mut played.ask("pause on"));

  let tick: u64 = wait_still(&played);

  assert_eq!(
    played.run("noclip").lines,
    ["Movement switched", "Taken once the game steps again"]
  );

  let mode = |played: &Played| {
    played
      .game
      .as_ref()
      .expect("a game runs")
      .snapshot(|stepper| stepper.get_state().get_player_mover().expect("a mover").get_mode())
      .recv_timeout(WAIT)
      .expect("the loop answers")
  };

  assert_eq!(mode(&played), MovementMode::Fly, "waiting for the tick that takes it");

  wait_line(&mut played.ask("step 1"));

  assert_eq!(wait_still(&played), tick + 1);
  assert_eq!(mode(&played), MovementMode::Walk, "taken by the step's tick");

  wait_line(&mut played.ask("pause off"));

  assert_eq!(wait_line(&mut played.ask("noclip")).lines, ["Movement switched"]);
}

/// Waits until the running loop publishes its first frame, which the actor view reads.
fn wait_frame(played: &Played) {
  let deadline: Instant = Instant::now() + WAIT;

  while played
    .game
    .as_ref()
    .expect("a game runs")
    .get_snapshots()
    .get_latest()
    .is_none()
  {
    assert!(Instant::now() < deadline, "the loop never published a frame");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn free_camera_switches_the_flight_from_where_the_actor_view_stands() {
  let mut stopped: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    stopped.run("camera free"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );

  let mut played: Played = Played::running(LoopSession::default());

  wait_frame(&played);

  assert_eq!(
    played.run("camera free").lines,
    ["Free camera at x 0.0 y 0.0 z 0.0, 10 m/s; the actor stands where it was"]
  );
  assert!(played.camera_manager.is_free());
  assert_eq!(
    played
      .camera_manager
      .get_free_flight()
      .map(|flight| flight.get_camera(Instant::now()).position),
    Some(Vec3::ZERO)
  );
  assert_eq!(played.run("camera free ON").lines, ["The free camera flies already"]);
  assert_eq!(
    played.run("camera free").lines,
    ["Free camera off: the view follows the actor"]
  );
  assert!(!played.camera_manager.is_free());
  assert_eq!(
    played.run("camera free off").lines,
    ["The view follows the actor already"]
  );
  assert!(played.run("camera free maybe").is_failed);
  assert!(!played.camera_manager.is_free(), "a refusal changes nothing");
}

/// Counter of commands taken per tick, as a recording writes them.
struct CountingObserver {
  taken: Arc<AtomicUsize>,
}

impl LoopObserver<GameState> for CountingObserver {
  fn on_commands(&mut self, _: u64, commands: &[GameCommand]) {
    self.taken.fetch_add(commands.len(), Ordering::SeqCst);
  }

  fn on_step(&mut self, _: &LoopStepper<GameState>) {}

  fn on_restore(&mut self, _: u64, _: &LoopStepper<GameState>) {}
}

#[test]
fn free_camera_flies_while_paused_sending_the_loop_nothing() {
  let taken: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(CountingObserver {
      taken: Arc::clone(&taken),
    })),
    ..LoopSession::default()
  });

  wait_frame(&played);
  wait_line(&mut played.ask("pause on"));

  let tick: u64 = wait_still(&played);

  assert!(!played.run("camera free on").is_failed, "a pause refuses it not");
  assert!(played.camera_manager.is_free());
  // Ticks stepped under the flight take nothing from it, and it flies on.
  wait_line(&mut played.ask("step 10"));
  assert_eq!(wait_still(&played), tick + 10);
  assert!(played.camera_manager.is_free());
  assert!(!played.run("camera free off").is_failed);
  assert_eq!(taken.load(Ordering::SeqCst), 0);
}

#[test]
fn free_camera_flies_during_a_replay_which_refuses_live_commands() {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(100_000);

  let mut played: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  wait_frame(&played);

  assert!(played.run("noclip").is_failed, "a live command is let go");
  assert!(!played.run("camera free on").is_failed);
  assert!(played.camera_manager.is_free());
}

#[test]
fn window_input_shows_alone_and_switches_on_and_off_whether_a_game_runs_or_not() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("window_input").lines,
    ["window_input on", "The window's keyboard and mouse play"]
  );
  assert!(played.window_input.is_playing(), "shown, not switched");
  assert_eq!(
    played.run("window_input OFF").lines,
    [
      "window_input off",
      "The window's keyboard and mouse play nothing: only the control endpoint's input does"
    ]
  );
  assert!(!played.window_input.is_playing());
  assert!(
    played.window_input.take_release(),
    "play is asked to let go of what is held"
  );
  assert_eq!(played.run("window_input").lines[0], "window_input off");
  assert_eq!(played.run("window_input off").lines[2], "It stood so already");
  assert!(!played.window_input.take_release(), "nothing more to let go");
  assert!(played.run("window_input maybe").is_failed);
  assert!(!played.window_input.is_playing(), "a refusal changes nothing");
  assert_eq!(played.run("window_input on").lines[0], "window_input on");
  assert!(played.window_input.is_playing());
}

#[test]
fn window_input_switches_while_paused_and_during_a_replay_sending_the_loop_nothing() {
  let taken: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(CountingObserver {
      taken: Arc::clone(&taken),
    })),
    ..LoopSession::default()
  });

  wait_frame(&played);

  assert!(!played.run("window_input off").is_failed, "running");

  wait_line(&mut played.ask("pause on"));

  let tick: u64 = wait_still(&played);

  assert!(!played.run("window_input on").is_failed, "a pause refuses it not");
  assert!(!played.run("window_input off").is_failed);
  wait_line(&mut played.ask("step 10"));
  assert_eq!(wait_still(&played), tick + 10);
  assert!(!played.window_input.is_playing());
  assert_eq!(taken.load(Ordering::SeqCst), 0, "no tick took a command from a switch");

  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(100_000);

  let mut replaying: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  wait_frame(&replaying);

  assert!(replaying.run("noclip").is_failed, "a live command is let go");
  assert!(!replaying.run("window_input off").is_failed);
  assert!(!replaying.window_input.is_playing());
}

#[test]
fn screenshot_takes_clean_or_tools_and_refuses_anything_else() {
  let mut played: Played = Played::running(LoopSession::default());
  let asked = |kind: GameScreenshotKind| {
    vec![GameScreenshotAskedFixture {
      kind,
      place: GameScreenshotPlace::Screenshots,
    }]
  };

  for (line, kind) in [
    ("screenshot", GameScreenshotKind::Clean),
    ("screenshot clean", GameScreenshotKind::Clean),
    ("screenshot  tools ", GameScreenshotKind::Tools),
    ("screenshot TOOLS", GameScreenshotKind::Tools),
  ] {
    let mut reply: ConsoleReply = played.ask(line);

    assert!(
      reply.try_answer(Instant::now()).is_none(),
      "'{line}' answers once saved"
    );
    assert_eq!(
      played.answer_asks(|kind| Ok(screenshot_saved(kind))),
      asked(kind),
      "{line}"
    );
    assert_eq!(
      wait_line(&mut reply).lines,
      [
        String::from("Screenshot saved: ss_2026-11-30_14-03-22_(zaton).png"),
        format!(
          "In {}: 3840 x 2160 px, 14123456 bytes",
          std::path::Path::new("screenshots").display()
        )
      ]
    );
  }

  let mut failed: ConsoleReply = played.ask("screenshot");

  played.answer_asks(|_| Err(String::from("the window drew no frame to take in 10 s")));

  assert_eq!(
    wait_line(&mut failed),
    ConsoleAnswer::fail("No screenshot was saved: the window drew no frame to take in 10 s")
  );

  for (line, refusal) in [
    ("screenshot jpg", "'jpg' is no kind: one of clean, tools"),
    ("screenshot clean tools", "'tools' is past what screenshot takes"),
  ] {
    assert_eq!(played.run(line), ConsoleAnswer::fail(refusal));
  }

  assert!(
    played.answer_asks(|kind| Ok(screenshot_saved(kind))).is_empty(),
    "a refused line asks play nothing"
  );
}

#[test]
fn screenshot_while_the_level_opens_says_no_game_runs() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    played.run("screenshot"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );
  assert!(played.answer_asks(|kind| Ok(screenshot_saved(kind))).is_empty());
}

#[test]
fn a_screenshot_sends_the_loop_nothing_running_paused_or_replaying() {
  let taken: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(CountingObserver {
      taken: Arc::clone(&taken),
    })),
    ..LoopSession::default()
  });

  wait_frame(&played);

  let shoot = |played: &mut Played| {
    let mut reply: ConsoleReply = played.ask("screenshot tools");

    played.answer_asks(|kind| Ok(screenshot_saved(kind)));

    assert!(!wait_line(&mut reply).is_failed);
  };

  shoot(&mut played);
  wait_line(&mut played.ask("pause on"));

  let tick: u64 = wait_still(&played);

  shoot(&mut played);
  wait_line(&mut played.ask("step 10"));
  assert_eq!(wait_still(&played), tick + 10);
  assert_eq!(taken.load(Ordering::SeqCst), 0, "no tick took a command from a shot");

  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(100_000);

  let mut replaying: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  wait_frame(&replaying);
  assert!(replaying.run("noclip").is_failed, "a live command is let go");
  shoot(&mut replaying);
}

/// `save`, `load` and `saves delete` take the rest of the line as a name a save can have, spaces and all, or none
/// (`saves delete` needs one); `save` asks for a game running.
#[test]
fn takes_a_save_name_or_none_and_refuses_what_a_save_cannot_be_named() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(played.run("save").lines, vec![GameConsoleState::NO_GAME]);
  assert_eq!(played.run("save a b").lines, vec![GameConsoleState::NO_GAME]);
  // A name is text kept in the save, never a path: one only too long is refused.
  assert_eq!(played.run("save ../a/b?").lines, vec![GameConsoleState::NO_GAME]);
  assert!(played.run(&format!("load {}", "x".repeat(65))).lines[0].starts_with("No save can be named so"));
  assert_eq!(
    played.run("saves delete").lines,
    vec!["saves delete needs its name: saves delete <name>"]
  );

  let mut reply: ConsoleReply = played.ask("load  first light ");

  played.answer_asks(|kind| Ok(screenshot_saved(kind)));

  assert_eq!(
    wait_line(&mut reply).lines,
    vec!["Loaded 'first light' at tick 0, its digest proven"]
  );
}
