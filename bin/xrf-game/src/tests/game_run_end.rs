//! How a run's end reads on the exit line: a quit exits 0 saying why, from where a `quit` line came; a replay says it
//! ended, exiting 0 when it passed and with the wire's parted code when it parted.

use xrf_game_presentation::{GameConsoleSource, GameQuitReason, GameRunEnd};
use xrf_game_server::{GameReplayPartedField, GameReplayVerdict};
use xrf_game_wire::GameLaunch;

use crate::run::game_exit::GameExit;

#[test]
fn says_why_a_quit_ended_the_run_exiting_zero() {
  let window: GameRunEnd = GameRunEnd::Quit(GameQuitReason::Window);
  let menu: GameRunEnd = GameRunEnd::Quit(GameQuitReason::Console(GameConsoleSource::Menu));

  assert_eq!(GameExit::from(window.clone()).code, 0);
  assert_eq!(
    GameExit::from(window).reason,
    "the window was closed or the system asked the game to quit"
  );
  assert_eq!(GameExit::from(menu.clone()).code, 0);
  assert_eq!(GameExit::from(menu).reason, "`quit` from the menu");
  assert_eq!(
    GameExit::from(GameRunEnd::Quit(GameQuitReason::BridgeEnded)).reason,
    "the bridge's input ended, by its `game_quit` or its exit"
  );
}

#[test]
fn says_a_replay_ended_the_run_with_its_verdicts_code() {
  let verdict: GameReplayVerdict = GameReplayVerdict {
    end: 600,
    matched: 4,
    recorded: 10,
    parted_at: Some(300),
    parted_fields: Some(vec![GameReplayPartedField {
      path: String::from("world.stores.intents"),
      tick: 300,
    }]),
    is_recorded_again: false,
  };
  let parted: GameExit = GameExit::from(GameRunEnd::Replayed(verdict.clone()));
  let recorded_again: GameExit = GameExit::from(GameRunEnd::Replayed(GameReplayVerdict {
    is_recorded_again: true,
    ..verdict
  }));

  assert_eq!(parted.code, GameLaunch::PARTED_EXIT_CODE);
  assert_eq!(parted.reason, "the replay reached its recording's end");
  assert_eq!(recorded_again.code, 0);
}
