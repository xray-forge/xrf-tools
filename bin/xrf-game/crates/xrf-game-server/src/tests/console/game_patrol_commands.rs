use xrf_game_console::ConsoleAnswer;
use xrf_game_state::fixtures::fixture_states::patrol_state;

use crate::fixtures::fixture_server::wait_line;
use crate::tests::fixtures::ServerConsole;

#[test]
fn lists_the_patrols_by_how_far_their_first_points_are() {
  let mut console: ServerConsole = ServerConsole::over(patrol_state());
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  // The actor stands at the origin, 20.1 m from the first point.
  assert_eq!(answer("patrol list").lines, ["walk    3 points    20.1 m"]);
  assert!(answer("patrol list 0").is_failed);
}

#[test]
fn completes_the_patrol_command_by_name() {
  let mut console: ServerConsole = ServerConsole::default();

  assert_eq!(console.complete("patrol l").line, "patrol list ");
}
