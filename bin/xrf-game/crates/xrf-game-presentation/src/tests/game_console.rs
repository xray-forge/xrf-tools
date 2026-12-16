//! Presentation's console played alone: settings and bindings, starting, travelling and stopping a game, the
//! running game's reads and commands, replays, the free camera and window input, and save names.

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};
use xrf_game_command::{CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_loop::{GameLoop, LoopCommandLog, LoopSession};
use xrf_game_objects::ObjectId;
use xrf_game_server::{GameServerGame, GameServerLine};
use xrf_game_settings::{GamePreset, GameSettings, GameSettingsGroup};
use xrf_game_state::fixtures::fixture_states::{CommandCount, NEXT_LEVEL, STALKERS, next_level, player_id};
use xrf_game_state::{
  GameCommand, GameLoadSource, GamePauseReason, GameRules, GameState, GameTimeCommand, GameWorldCommand,
};
use xrf_math::glam::Vec3;

use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::fixtures::fixture_console::wait_line;
use crate::fixtures::fixture_played::WAIT;
use crate::fixtures::fixture_presentation::StubView;
use crate::input::game_action::GameAction;
use crate::play::game_flow_stage::GameFlowStage;
use crate::tests::fixtures::Played;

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

  played.wait_frame();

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

  played.wait_frame();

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
    server: GameServerGame {
      game_loop: &game,
      alife_history: &played.alife_history,
    },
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
fn free_camera_switches_the_flight_from_where_the_actor_view_stands() {
  let mut stopped: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    stopped.run("camera free"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start <spawn>'")
  );

  let mut played: Played = Played::running(LoopSession::default());

  played.wait_frame();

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

#[test]
fn free_camera_flies_while_paused_sending_the_loop_nothing() {
  let taken: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(CommandCount(Arc::clone(&taken)))),
    ..LoopSession::default()
  });

  played.wait_frame();
  wait_line(&mut played.ask("pause on"));

  let tick: u64 = played.wait_still();

  assert!(!played.run("camera free on").is_failed, "a pause refuses it not");
  assert!(played.camera_manager.is_free());
  // Ticks stepped under the flight take nothing from it, and it flies on.
  wait_line(&mut played.ask("step 10"));
  assert_eq!(played.wait_still(), tick + 10);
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

  played.wait_frame();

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
    observer: Some(Box::new(CommandCount(Arc::clone(&taken)))),
    ..LoopSession::default()
  });

  played.wait_frame();

  assert!(!played.run("window_input off").is_failed, "running");

  wait_line(&mut played.ask("pause on"));

  let tick: u64 = played.wait_still();

  assert!(!played.run("window_input on").is_failed, "a pause refuses it not");
  assert!(!played.run("window_input off").is_failed);
  wait_line(&mut played.ask("step 10"));
  assert_eq!(played.wait_still(), tick + 10);
  assert!(!played.window_input.is_playing());
  assert_eq!(taken.load(Ordering::SeqCst), 0, "no tick took a command from a switch");

  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(100_000);

  let mut replaying: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  replaying.wait_frame();

  assert!(replaying.run("noclip").is_failed, "a live command is let go");
  assert!(!replaying.run("window_input off").is_failed);
  assert!(!replaying.window_input.is_playing());
}

/// `save`, `load` and `saves delete` take the rest of the line as a name a save can have, spaces and all, or none
/// (`saves delete` needs one); `save` asks for a game running.
#[test]
fn takes_a_save_name_or_none_and_refuses_what_a_save_cannot_be_named() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(played.run("save").lines, vec![GameServerLine::NO_GAME]);
  assert_eq!(played.run("save a b").lines, vec![GameServerLine::NO_GAME]);
  // A name is text kept in the save, never a path: one only too long is refused.
  assert_eq!(played.run("save ../a/b?").lines, vec![GameServerLine::NO_GAME]);
  assert!(played.run(&format!("load {}", "x".repeat(65))).lines[0].starts_with("No save can be named so"));
  assert_eq!(
    played.run("saves delete").lines,
    vec!["saves delete needs its name: saves delete <name>"]
  );

  let mut reply: ConsoleReply = played.ask("load  first light ");

  played.answer_asks(|_| panic!("no screenshot is asked"));

  assert_eq!(
    wait_line(&mut reply).lines,
    vec!["Loaded 'first light' at tick 0, its digest proven"]
  );
}
