use std::path::PathBuf;

use xrf_game_wire::GameLaunch;

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::log::game_logs::GameLogs;

#[test]
fn refuses_a_start_before_any_process_starts() {
  // An executable that does not exist: a start that reached it would fail as one that cannot start.
  let mut bridge: GameBridge =
    GameBridge::new(PathBuf::from("no-such-game.exe"), GameLogs::new(Vec::new()), Vec::new());
  let refusal: String = bridge
    .start(&GameLaunch {
      record: Some(String::from("a.jsonl")),
      replay: Some(String::from("a.jsonl")),
      spawn: None,
      ..GameLaunch::new("r", "l")
    })
    .expect_err("refused")
    .to_string();

  assert!(
    refusal.contains("'replay' and 'record' name the same file"),
    "{refusal}"
  );
  assert!(!refusal.contains("cannot start"), "no process was started: {refusal}");
  assert!(
    bridge
      .start(&GameLaunch::new("r", "l"))
      .expect_err("no such game")
      .to_string()
      .contains("cannot start"),
    "a start in bounds reaches the executable"
  );
}
