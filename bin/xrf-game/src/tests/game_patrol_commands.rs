use std::sync::Arc;

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_navigation::{PatrolCommand, PatrolRouteType};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{patrol_state, start_loop};

use crate::console::commands::game_patrol_commands::GamePatrolCommands;
use crate::console::game_console::GameConsole;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::tests::fixtures::{console, extensions, lend_play, run_line, wait_line};
use crate::view::game_camera_manager::GameCameraManager;

#[test]
fn reads_a_patrol_line_into_its_command_or_says_why_not() {
  assert_eq!(
    GamePatrolCommands::read_command("12 walk"),
    Ok(PatrolCommand::Follow {
      object: 12,
      patrol: String::from("walk"),
      route_type: PatrolRouteType::Continue,
    })
  );
  assert_eq!(
    GamePatrolCommands::read_command(" 12  walk  STOP "),
    Ok(PatrolCommand::Follow {
      object: 12,
      patrol: String::from("walk"),
      route_type: PatrolRouteType::Stop,
    })
  );
  assert_eq!(
    GamePatrolCommands::read_command("12"),
    Ok(PatrolCommand::Stop { object: 12 })
  );

  for line in ["", "twelve walk", "12 walk back", "12 walk stop now"] {
    assert!(GamePatrolCommands::read_command(line).is_err(), "'{line}'");
  }
}

#[test]
fn walks_and_stops_a_creature_by_console_lines_answered_once_the_tick_took_them() {
  let game: GameLoop<GameState> = start_loop(patrol_state(), LoopSession::default());
  let camera_manager: Arc<GameCameraManager> = Arc::new(GameCameraManager::default());
  let mut console: GameConsole = console();
  let mut answer =
    |line: &str| -> ConsoleAnswer { wait_line(&mut run_line(&mut console, Some(&game), &camera_manager, line)) };

  assert_eq!(
    answer("set_patrol_path 1 walk"),
    ConsoleAnswer::succeed(vec![String::from(
      "Object 1 walks patrol 'walk', turning back at a dead end"
    )])
  );
  assert_eq!(
    answer("set_patrol_path 1 walk stop"),
    ConsoleAnswer::succeed(vec![String::from(
      "Object 1 walks patrol 'walk', stopping at a dead end"
    )])
  );
  assert_eq!(
    answer("set_patrol_path 1"),
    ConsoleAnswer::succeed(vec![String::from("Object 1 stops its patrol walk")])
  );
  assert_eq!(
    answer("set_patrol_path 1"),
    ConsoleAnswer::fail("Not taken: object 1 follows no patrol")
  );
  assert_eq!(
    answer("set_patrol_path 999 walk"),
    ConsoleAnswer::fail("Not taken: no object has id 999")
  );
  assert!(answer("set_patrol_path one walk").is_failed);
  // The patrol is 20.1 m from the actor at the origin, at its first point.
  assert_eq!(answer("patrol_list").lines, ["walk    3 points    20.1 m"]);
  assert!(answer("patrol_list 0").is_failed);
}

#[test]
fn completes_the_patrol_commands_by_name() {
  let mut console: GameConsole = console();
  let mut settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut extensions: GameExtensions = extensions();
  let mut window_input: GameWindowInput = GameWindowInput::default();

  assert_eq!(
    console
      .complete(lend_play(&mut settings, &mut extensions, &mut window_input), "set_pat")
      .line,
    "set_patrol_path "
  );
  assert_eq!(
    console
      .complete(lend_play(&mut settings, &mut extensions, &mut window_input), "patrol_l")
      .line,
    "patrol_list "
  );
}
