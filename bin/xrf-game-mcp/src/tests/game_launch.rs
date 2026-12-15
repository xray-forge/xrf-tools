use std::path::PathBuf;
use std::time::Duration;

use serde_json::{Value, json};
use xrf_game_wire::GameLaunch;

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::log::game_logs::GameLogs;
use crate::server::mcp_tools::McpTools;

/// Returns the command line `game_verify_replay` starts the game with for `arguments`.
fn verify_line(arguments: &Value) -> Vec<String> {
  let (launch, _): (GameLaunch, Duration) = McpTools::read_verify(arguments).expect("the arguments read");

  GameBridge::create_verify(&launch)
    .expect("the verify is taken")
    .create_command_line()
}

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

#[test]
fn verifies_a_replay_headless_with_no_window_or_endpoint_on_its_line_unless_told_not_to() {
  assert_eq!(
    verify_line(&json!({ "root": "r", "replay": "a.jsonl", "save_every": 100 })),
    [
      "--root=r",
      "--replay=a.jsonl",
      "--fast-forward",
      "--exit-at-end",
      "--save-every=100",
      "--headless"
    ]
  );
  assert_eq!(
    verify_line(&json!({ "root": "r", "replay": "a.jsonl", "headless": true })),
    [
      "--root=r",
      "--replay=a.jsonl",
      "--fast-forward",
      "--exit-at-end",
      "--headless"
    ]
  );
}

#[test]
fn verifies_a_replay_windowed_with_window_input_off_as_before_when_headless_is_false() {
  assert_eq!(
    verify_line(&json!({ "root": "r", "replay": "a.jsonl", "headless": false, "preset": "high", "set": ["view.x=1"] })),
    [
      "--root=r",
      "--preset=high",
      "--set=view.x=1",
      "--replay=a.jsonl",
      "--fast-forward",
      "--exit-at-end",
      "--window-input=off",
      "--draw-hidden"
    ]
  );

  // Either way a verify in bounds reaches the executable, which does not exist.
  for headless in [true, false] {
    let mut bridge: GameBridge =
      GameBridge::new(PathBuf::from("no-such-game.exe"), GameLogs::new(Vec::new()), Vec::new());
    let (launch, within): (GameLaunch, Duration) =
      McpTools::read_verify(&json!({ "root": "r", "replay": "a.jsonl", "headless": headless })).expect("read");

    assert!(
      bridge
        .verify_replay(&launch, within)
        .expect_err("no such game")
        .to_string()
        .contains("cannot start"),
      "headless {headless}"
    );
  }
}
