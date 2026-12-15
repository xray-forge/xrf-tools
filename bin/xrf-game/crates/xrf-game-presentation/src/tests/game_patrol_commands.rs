use std::sync::Arc;

use xrf_game_command::{CommandDeclaration, CommandValues};
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::{GameLoop, LoopSession};
use xrf_game_navigation::PatrolRouteType;
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::{patrol_state, start_loop};

use crate::console::commands::patrol::game_patrol_walk_command::{GamePatrolWalkArguments, GamePatrolWalkCommand};
use crate::console::game_console::GameConsole;
use crate::fixtures::fixture_console::{lend_play, run_line, wait_line};
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::tests::fixtures::console;
use crate::view::game_camera_manager::GameCameraManager;

/// The arguments `patrol walk` reads from `words`, or its refusal's words.
fn read_walk(words: &str) -> Result<GamePatrolWalkArguments, String> {
  CommandValues::read_words(&GamePatrolWalkCommand::signature(), words)
    .and_then(|values| GamePatrolWalkCommand::read_arguments(&values))
    .map_err(|refusal| refusal.to_string())
}

#[test]
fn reads_a_patrol_walk_line_into_its_arguments_or_says_why_not() {
  assert_eq!(
    read_walk("12 walk"),
    Ok(GamePatrolWalkArguments {
      id: 12,
      patrol: Some(String::from("walk")),
      route: None,
    })
  );
  assert_eq!(
    read_walk(" 12  walk  stop "),
    Ok(GamePatrolWalkArguments {
      id: 12,
      patrol: Some(String::from("walk")),
      route: Some(PatrolRouteType::Stop),
    })
  );
  assert_eq!(
    read_walk("12"),
    Ok(GamePatrolWalkArguments {
      id: 12,
      patrol: None,
      route: None,
    })
  );

  for (words, refusal) in [
    (
      "",
      "patrol walk needs its id: patrol walk <id> [patrol] [continue|stop]",
    ),
    ("twelve walk", "id is a whole number, not 'twelve'"),
    ("12 walk back", "'back' is no route: one of stop, continue"),
    ("12 walk stop now", "'now' is past what patrol walk takes"),
  ] {
    assert_eq!(read_walk(words), Err(String::from(refusal)), "'{words}'");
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
    answer("patrol walk 1 walk"),
    ConsoleAnswer::succeed(vec![String::from(
      "Object 1 walks patrol 'walk', turning back at a dead end"
    )])
  );
  assert_eq!(
    answer("patrol walk 1 walk stop"),
    ConsoleAnswer::succeed(vec![String::from(
      "Object 1 walks patrol 'walk', stopping at a dead end"
    )])
  );
  assert_eq!(
    answer("patrol walk 1"),
    ConsoleAnswer::succeed(vec![String::from("Object 1 stops its patrol walk")])
  );
  assert_eq!(
    answer("patrol walk 1"),
    ConsoleAnswer::fail("Not taken: object 1 follows no patrol")
  );
  assert_eq!(
    answer("patrol walk 999 walk"),
    ConsoleAnswer::fail("Not taken: no object has id 999")
  );
  assert!(answer("patrol walk one walk").is_failed);
  // The patrol is 20.1 m from the actor at the origin, at its first point.
  assert_eq!(answer("patrol list").lines, ["walk    3 points    20.1 m"]);
  assert!(answer("patrol list 0").is_failed);
}

#[test]
fn completes_the_patrol_commands_by_name() {
  let mut console: GameConsole = console();
  let mut settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut extensions: GameExtensions = GameExtensions::default();
  let mut window_input: GameWindowInput = GameWindowInput::default();

  assert_eq!(
    console
      .complete(lend_play(&mut settings, &mut extensions, &mut window_input), "patrol w")
      .line,
    "patrol walk "
  );
  assert_eq!(
    console
      .complete(lend_play(&mut settings, &mut extensions, &mut window_input), "patrol l")
      .line,
    "patrol list "
  );
}
