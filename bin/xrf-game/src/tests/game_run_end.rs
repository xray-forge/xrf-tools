//! How a run's end reads on the exit line: a quit exits 0 saying why, from where a `quit` line came; a replay says it
//! ended, exiting 0 when it passed and with the wire's parted code when it parted.

use xrf_game_state::GameReplayVerdict;
use xrf_game_wire::GameLaunch;

use crate::console::flight::game_console_source::GameConsoleSource;
use crate::run::game_quit_reason::GameQuitReason;
use crate::run::game_run::GameRun;
use crate::run::game_run_end::GameRunEnd;

#[test]
fn says_why_a_quit_ended_the_run_exiting_zero() {
  let window: GameRunEnd = GameRunEnd::Quit(GameQuitReason::Window);
  let menu: GameRunEnd = GameRunEnd::Quit(GameQuitReason::Console(GameConsoleSource::Menu));

  assert_eq!(GameRun::get_exit_code(&window), 0);
  assert_eq!(
    window.describe(),
    "the window was closed or the system asked the game to quit"
  );
  assert_eq!(GameRun::get_exit_code(&menu), 0);
  assert_eq!(menu.describe(), "`quit` from the menu");
  assert_eq!(
    GameRunEnd::Quit(GameQuitReason::BridgeEnded).describe(),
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
    parted_fields: Some(vec![String::from("world.stores.intents")]),
    is_recorded_again: false,
  };
  let parted: GameRunEnd = GameRunEnd::Replayed(verdict.clone());
  let recorded_again: GameRunEnd = GameRunEnd::Replayed(GameReplayVerdict {
    is_recorded_again: true,
    ..verdict
  });

  assert_eq!(GameRun::get_exit_code(&parted), GameLaunch::PARTED_EXIT_CODE);
  assert_eq!(parted.describe(), "the replay reached its recording's end");
  assert_eq!(GameRun::get_exit_code(&recorded_again), 0);
}
