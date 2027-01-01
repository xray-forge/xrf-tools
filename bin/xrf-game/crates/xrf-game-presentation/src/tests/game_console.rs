//! Console without the tools: settings, bindings, the server's commands, the free camera and window input.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{LoopCommandLog, LoopSession};
use xrf_game_server::fixtures::fixture_server::wait_line;
use xrf_game_settings::{GamePreset, GameSettings, GameSettingsGroup};
use xrf_game_state::fixtures::fixture_states::{CommandCount, CommandSources};
use xrf_game_state::{GameCommand, GameCommandSource};
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedResources;

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_input_action::GameInputAction;
use crate::tests::fixtures::{Played, create_actions};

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
  let directory: PathBuf = GeneratedResources::path("game/console-save");
  let file: PathBuf = directory.join("settings.ltx");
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
      .settings
      .view
      .shadows
      .resolution,
    1024
  );
  assert_eq!(
    played.run("settings save").lines,
    vec!["No setting changed since the last save"]
  );

  let _ = xrf_fs::remove_dir_all(&directory);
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
  assert_eq!(played.store.get().input.bindings.get("forward"), Some("Up"));

  // `none` restores the tree's binding, and unknown actions and keys are refused.
  assert_eq!(
    played.run("bind forward none").lines,
    vec!["input.bindings.forward = none"]
  );
  assert_eq!(played.store.get().input.bindings.get("forward"), None);
  assert!(played.run("bind fly W").is_failed);
  assert!(played.run("input.bindings.fly W").is_failed);
  assert!(played.run("bind forward Nowhere").is_failed);
}

#[test]
fn helps_with_and_completes_binds_actions_from_every_action_the_game_binds() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());
  let names: Vec<&str> = GameInputAction::ALL
    .into_iter()
    .map(GameInputAction::get_name)
    .collect();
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

  // The help must not repeat the action list, which could go stale.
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
fn takes_away_a_key_of_an_action_the_game_does_not_have_and_knows_no_other_such_action() {
  let mut settings: GameSettings = GameSettings::default();

  settings.input.bindings.set("draw_tool", Some(String::from("T")));

  let mut played: Played = Played::new(settings, Vec::new());

  assert!(!played.run("help input.bindings.draw_tool").is_failed);
  assert!(played.run("help input.bindings.fly").is_failed);
  assert_eq!(played.complete("bind draw").choices.len(), 1);
  assert_eq!(
    played.run("bind draw_tool none").lines,
    ["input.bindings.draw_tool = none"]
  );
  assert!(played.run("bind draw_tool T").is_failed, "gone with its key");
}

#[test]
fn binds_and_completes_the_actions_the_games_definitions_declare() {
  let mut played: Played = Played::new(GameSettings::default(), Vec::new());

  played.actions = create_actions(&[("draw_tool", &["wrist", "belt"])]);

  assert_eq!(played.run("bind draw_tool kT").lines, ["input.bindings.draw_tool = T"]);
  assert_eq!(
    played.run("input.bindings.draw_tool Y").lines,
    ["input.bindings.draw_tool = Y"]
  );

  let offered: Vec<(String, String)> = played
    .complete("bind draw")
    .choices
    .into_iter()
    .map(|choice| (choice.name, choice.hint))
    .collect();

  assert_eq!(
    offered,
    [(
      String::from("draw_tool"),
      String::from("takes the item of wrist or belt in hand or puts it away")
    )]
  );
}

#[test]
fn helps_with_completes_and_supplies_the_servers_commands_as_its_own() {
  let mut played: Played = Played::running(LoopSession::default());
  let help: Vec<String> = played.run("help").lines;

  assert!(
    help
      .iter()
      .any(|line| line.starts_with("status - shows the state of the game"))
  );
  assert!(
    help
      .iter()
      .any(|line| line.starts_with("alife - shows the state of A-Life"))
  );
  assert!(
    help
      .iter()
      .any(|line| line.starts_with("  alife status - shows the state of A-Life"))
  );
  assert_eq!(played.complete("alife s").line, "alife status ");
  assert_eq!(played.complete("travel HI").line, "travel hilltop ");
  assert_eq!(played.run("help travel").lines[1], "level: shore, hilltop");
}

#[test]
fn free_camera_switches_the_flight_from_where_the_actor_view_stands() {
  let mut stopped: Played = Played::new(GameSettings::default(), Vec::new());

  assert_eq!(
    stopped.run("camera free"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );

  let mut played: Played = Played::running(LoopSession::default());

  played.server.wait_frame();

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

  played.server.wait_frame();
  wait_line(&mut played.ask("pause on"));

  let tick: u64 = played.server.wait_still();

  assert!(!played.run("camera free on").is_failed, "a pause refuses it not");
  assert!(played.camera_manager.is_free());
  wait_line(&mut played.ask("step 10"));
  assert_eq!(played.server.wait_still(), tick + 10);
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

  played.server.wait_frame();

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

  played.server.wait_frame();

  assert!(!played.run("window_input off").is_failed, "running");

  wait_line(&mut played.ask("pause on"));

  let tick: u64 = played.server.wait_still();

  assert!(!played.run("window_input on").is_failed, "a pause refuses it not");
  assert!(!played.run("window_input off").is_failed);
  wait_line(&mut played.ask("step 10"));
  assert_eq!(played.server.wait_still(), tick + 10);
  assert!(!played.window_input.is_playing());
  assert_eq!(taken.load(Ordering::SeqCst), 0, "no tick took a command from a switch");

  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(100_000);

  let mut replaying: Played = Played::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  replaying.server.wait_frame();

  assert!(replaying.run("noclip").is_failed, "a live command is let go");
  assert!(!replaying.run("window_input off").is_failed);
  assert!(!replaying.window_input.is_playing());
}

#[test]
fn sends_a_lines_commands_as_who_ran_the_line() {
  let sources: CommandSources = CommandSources::default();
  let mut played: Played = Played::running(LoopSession {
    observer: Some(Box::new(sources.clone())),
    ..LoopSession::default()
  });

  for source in [
    GameConsoleSource::Drawer,
    GameConsoleSource::Agent,
    GameConsoleSource::Tools,
    GameConsoleSource::Key,
  ] {
    played.source = source;

    assert!(!wait_line(&mut played.ask("noclip")).is_failed);
  }

  assert_eq!(
    sources.get(),
    [
      GameCommandSource::Console,
      GameCommandSource::Tools,
      GameCommandSource::Tools,
      GameCommandSource::Player
    ]
  );
}
