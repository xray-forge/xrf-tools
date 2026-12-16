//! The menu's hold over a game played, beside the server's developer pause.

use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopSession;
use xrf_game_server::fixtures::fixture_server::wait_line;
use xrf_game_settings::GameSettings;
use xrf_game_state::GamePauseReason;

use crate::tests::fixtures::Played;

#[test]
fn menu_holds_the_game_under_its_own_reason_leaving_the_developer_pause_alone() {
  let mut played: Played = Played::running(LoopSession::default());
  let opened: ConsoleAnswer = wait_line(&mut played.ask("menu"));

  assert_eq!(opened.lines[0], "Menu open");
  assert!(opened.lines[1].starts_with("Paused at tick "), "{opened:?}");
  assert!(played.server.read_pace().is_held_by(GamePauseReason::MENU));
  assert!(!played.server.read_pace().is_held_by(GamePauseReason::DEVELOPER));

  // The developer pause stands on its own: closing the menu leaves it holding, and `pause` never opens a menu.
  wait_line(&mut played.ask("pause on"));

  assert_eq!(
    wait_line(&mut played.ask("menu")).lines,
    ["Menu closed", "Still paused by: developer"]
  );
  assert!(!played.server.read_pace().is_held_by(GamePauseReason::MENU));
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
