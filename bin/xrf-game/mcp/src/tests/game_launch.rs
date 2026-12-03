use std::path::PathBuf;

use serde_json::{Value, json};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_launch::GameLaunch;
use crate::bridge::game_launch_mode::GameLaunchMode;
use crate::bridge::game_launch_window_input::GameLaunchWindowInput;
use crate::bridge::log::game_logs::GameLogs;

/// Parses `arguments` as a start, which must succeed.
fn launch(arguments: Value) -> GameLaunch {
  GameLaunch::of(&arguments).expect("the arguments read")
}

/// Returns why `arguments` are refused when parsed or checked, before any start.
fn refuse(arguments: Value) -> String {
  match GameLaunch::of(&arguments) {
    Ok(launch) => launch.check().unwrap_or_else(|| panic!("{arguments} is taken")),
    Err(error) => error,
  }
}

#[test]
fn starts_the_root_and_spawn_alone_with_every_other_option_the_games_default() {
  let started: GameLaunch = launch(json!({ "root": "C:/Games/anomaly", "spawn": "all" }));

  assert_eq!(started, GameLaunch::new("C:/Games/anomaly", "all"));
  assert_eq!(started.check(), None);
  assert_eq!(
    started.create_command_line(),
    ["--root=C:/Games/anomaly", "--start=all"],
    "no window input passed: the game's own default, on"
  );
}

#[test]
fn opens_the_menu_with_the_root_alone() {
  let opened: GameLaunch = launch(json!({ "root": "C:/Games/anomaly", "preset": "high" }));

  assert_eq!(opened.check(), None);
  assert_eq!(
    opened.create_command_line(),
    ["--root=C:/Games/anomaly", "--preset=high"]
  );
}

#[test]
fn makes_each_typed_field_the_option_it_names() {
  let started: GameLaunch = launch(json!({
    "root": "C:/Games/anomaly",
    "spawn": "all",
    "mode": "walk",
    "seed": 7,
    "record": "C:/runs/walk.jsonl",
    "paused": true,
    "preset": "high",
    "set": ["window.mode=windowed", "view.shadows.resolution = 2048"],
    "window_input": "off"
  }));

  assert_eq!(started.mode, Some(GameLaunchMode::Walk));
  assert_eq!(started.window_input, Some(GameLaunchWindowInput::Off));
  assert_eq!(started.check(), None);
  assert_eq!(
    started.create_command_line(),
    [
      "--root=C:/Games/anomaly",
      "--start=all",
      "--mode=walk",
      "--seed=7",
      "--preset=high",
      "--set=window.mode=windowed",
      "--set=view.shadows.resolution = 2048",
      "--record=C:/runs/walk.jsonl",
      "--paused",
      "--window-input=off"
    ]
  );
  assert_eq!(
    launch(json!({ "root": "r", "spawn": "l", "mode": "fly", "window_input": "on", "paused": false }))
      .create_command_line(),
    ["--root=r", "--start=l", "--mode=fly", "--window-input=on"]
  );
}

#[test]
fn starts_a_replay_by_its_recording_alone() {
  let replay: GameLaunch =
    launch(json!({ "root": "C:/Games/anomaly", "replay": "C:/runs/walk.jsonl", "paused": true }));

  assert_eq!(replay.check(), None);
  assert_eq!(
    replay.create_command_line(),
    ["--root=C:/Games/anomaly", "--replay=C:/runs/walk.jsonl", "--paused"]
  );
}

#[test]
fn keeps_a_value_starting_with_a_dash_its_options_own_word() {
  let started: GameLaunch = launch(json!({ "root": "--mcp", "spawn": "-all" }));

  assert_eq!(started.create_command_line(), ["--root=--mcp", "--start=-all"]);
}

#[test]
fn refuses_a_free_argument_list_and_any_field_the_tool_has_not_naming_those_it_has() {
  let refusal: String = refuse(json!({ "root": "r", "spawn": "l", "arguments": ["--seed", "7"] }));

  assert!(refusal.contains("unknown field `arguments`"), "{refusal}");
  assert!(
    refusal.contains("`seed`") && refusal.contains("`window_input`"),
    "{refusal}"
  );
}

#[test]
fn refuses_what_the_game_would_refuse_or_ignore_before_it_starts() {
  for (arguments, refusal) in [
    (json!({ "spawn": "all" }), "missing field `root`"),
    (
      json!({ "root": "r", "seed": 7 }),
      "'seed' is of the game started at once: name its 'spawn' too",
    ),
    (
      json!({ "root": "r", "record": "b.jsonl" }),
      "'record' is of the game started at once",
    ),
    (
      json!({ "root": "r", "paused": true }),
      "'paused' is of the game started at once",
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "record": "b.jsonl" }),
      "'replay' and 'record' cannot go together",
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "spawn": "all" }),
      "'spawn' cannot go with 'replay': a replay takes its spawn, seed and mode from its recording",
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "mode": "walk" }),
      "'mode' cannot go with 'replay'",
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "seed": 7 }),
      "'seed' cannot go with 'replay'",
    ),
    (
      json!({ "root": "r", "spawn": "l", "mode": "swim" }),
      "unknown variant `swim`",
    ),
    (
      json!({ "root": "r", "spawn": "l", "window_input": "maybe" }),
      "unknown variant `maybe`",
    ),
    (
      json!({ "root": "r", "spawn": "l", "seed": -1 }),
      "invalid value: integer `-1`",
    ),
    (
      json!({ "root": "r", "spawn": "l", "seed": 1.5 }),
      "invalid type: floating point `1.5`",
    ),
    (
      json!({ "root": "r", "spawn": "l", "paused": "yes" }),
      "invalid type: string \"yes\"",
    ),
  ] {
    let text: String = refuse(arguments.clone());

    assert!(text.contains(refusal), "{arguments}: {text}");
  }
}

#[test]
fn refuses_each_value_past_its_bound() {
  let long_path: String = "p".repeat(GameLaunch::LONGEST_PATH + 1);
  let long_name: String = "n".repeat(GameLaunch::LONGEST_NAME + 1);
  let long_set: String = format!("view.x={}", "1".repeat(GameLaunch::LONGEST_SET));
  let many_sets: Vec<String> = vec![String::from("view.x=1"); GameLaunch::MOST_SETS + 1];

  for (arguments, refusal) in [
    (json!({ "root": "", "spawn": "l" }), "'root' is empty".to_owned()),
    (json!({ "root": "  ", "spawn": "l" }), "'root' is empty".to_owned()),
    (
      json!({ "root": long_path, "spawn": "l" }),
      "'root' is 1025 characters long, past the 1024".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": long_name }),
      "'spawn' is 129 characters long, past the 128".to_owned(),
    ),
    (json!({ "root": "r", "spawn": "" }), "'spawn' is empty".to_owned()),
    (
      json!({ "root": "r", "replay": long_path }),
      "'replay' is 1025 characters long".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": "l", "record": long_path }),
      "'record' is 1025 characters long".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": "l", "preset": long_name }),
      "'preset' is 129 characters long".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": "l", "seed": GameLaunch::MOST_SEED + 1 }),
      format!("'seed' {} is past {}", GameLaunch::MOST_SEED + 1, GameLaunch::MOST_SEED),
    ),
    (
      json!({ "root": "r", "spawn": "l", "seed": u64::MAX }),
      format!("'seed' {} is past", u64::MAX),
    ),
    (
      json!({ "root": "r", "spawn": "l", "set": many_sets }),
      "'set' holds 65 settings, past the 64".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": "l", "set": [long_set] }),
      "a 'set' entry is 519 characters long, past the 512".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": "l", "set": ["windowed"] }),
      "'set' entry 'windowed' is not path=value".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": "l", "set": [" =2"] }),
      "'set' entry ' =2' is not path=value".to_owned(),
    ),
  ] {
    let text: String = refuse(arguments);

    assert!(text.contains(&refusal), "{refusal}: {text}");
  }

  assert_eq!(
    launch(json!({ "root": "r", "spawn": "l", "seed": GameLaunch::MOST_SEED })).check(),
    None,
    "the largest seed itself is taken"
  );
}

#[test]
fn refuses_a_start_before_any_process_starts() {
  // An executable that does not exist: a start that reached it would fail as one that cannot start.
  let mut bridge: GameBridge =
    GameBridge::new(PathBuf::from("no-such-game.exe"), GameLogs::new(Vec::new()), Vec::new());
  let refusal: String = bridge
    .start(&GameLaunch {
      record: Some(String::from("b.jsonl")),
      replay: Some(String::from("a.jsonl")),
      spawn: None,
      ..GameLaunch::new("r", "l")
    })
    .expect_err("refused")
    .to_string();

  assert!(
    refusal.contains("'replay' and 'record' cannot go together"),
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
