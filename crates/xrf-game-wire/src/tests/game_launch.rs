use serde_json::{Value, json};

use crate::launch::game_launch::GameLaunch;
use crate::launch::game_launch_mode::GameLaunchMode;
use crate::launch::game_launch_window_input::GameLaunchWindowInput;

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
    ["--root=C:/Games/anomaly", "--start=all", "--draw-hidden"],
    "no window input passed: the game's own default, on; a hidden window drawn, as an agent captures it anywhere"
  );
}

#[test]
fn opens_the_menu_with_the_root_alone() {
  let opened: GameLaunch = launch(json!({ "root": "C:/Games/anomaly", "preset": "high" }));

  assert_eq!(opened.check(), None);
  assert_eq!(
    opened.create_command_line(),
    ["--root=C:/Games/anomaly", "--preset=high", "--draw-hidden"]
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
      "--window-input=off",
      "--draw-hidden"
    ]
  );
  assert_eq!(
    launch(json!({ "root": "r", "spawn": "l", "mode": "fly", "window_input": "on", "paused": false }))
      .create_command_line(),
    [
      "--root=r",
      "--start=l",
      "--mode=fly",
      "--window-input=on",
      "--draw-hidden"
    ]
  );
}

#[test]
fn starts_a_replay_by_its_recording_alone() {
  let replay: GameLaunch =
    launch(json!({ "root": "C:/Games/anomaly", "replay": "C:/runs/walk.jsonl", "paused": true }));

  assert_eq!(replay.check(), None);
  assert_eq!(
    replay.create_command_line(),
    [
      "--root=C:/Games/anomaly",
      "--replay=C:/runs/walk.jsonl",
      "--paused",
      "--draw-hidden"
    ]
  );
}

#[test]
fn fast_forwards_a_replay_and_exits_at_its_end() {
  let check: GameLaunch = launch(json!({
    "root": "r",
    "replay": "a.jsonl",
    "fast_forward": true,
    "exit_at_end": true,
    "window_input": "off"
  }));

  assert_eq!(check.check(), None);
  assert_eq!(
    check.create_command_line(),
    [
      "--root=r",
      "--replay=a.jsonl",
      "--fast-forward",
      "--exit-at-end",
      "--window-input=off",
      "--draw-hidden"
    ]
  );
}

#[test]
fn saves_and_loads_a_replays_state_back_every_so_many_ticks() {
  let heavy: GameLaunch = launch(json!({ "root": "r", "replay": "a.jsonl", "save_every": 100 }));

  assert_eq!(heavy.check(), None);
  assert_eq!(
    heavy.create_command_line(),
    ["--root=r", "--replay=a.jsonl", "--save-every=100", "--draw-hidden"]
  );
}

#[test]
fn opens_a_save_at_once_and_records_the_game_from_it() {
  let opened: GameLaunch = launch(json!({
    "root": "r",
    "load": "C:/runs/quick.xrfgs",
    "mode": "walk",
    "record": "C:/runs/from-quick.jsonl",
    "paused": true
  }));

  assert_eq!(opened.check(), None);
  assert_eq!(
    opened.create_command_line(),
    [
      "--root=r",
      "--load=C:/runs/quick.xrfgs",
      "--mode=walk",
      "--record=C:/runs/from-quick.jsonl",
      "--paused",
      "--draw-hidden"
    ]
  );
}

#[test]
fn records_a_replay_again_into_a_new_file() {
  let again: GameLaunch = launch(json!({ "root": "r", "replay": "a.jsonl", "record": "b.jsonl" }));

  assert_eq!(again.check(), None);
  assert_eq!(
    again.create_command_line(),
    ["--root=r", "--record=b.jsonl", "--replay=a.jsonl", "--draw-hidden"]
  );
}

#[test]
fn keeps_a_value_starting_with_a_dash_its_options_own_word() {
  let started: GameLaunch = launch(json!({ "root": "--mcp", "spawn": "-all" }));

  assert_eq!(
    started.create_command_line(),
    ["--root=--mcp", "--start=-all", "--draw-hidden"]
  );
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
      "'seed' is of the game started at once: name its 'spawn' or 'load' too",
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
      json!({ "root": "r", "spawn": "l", "fast_forward": true }),
      "'fast_forward' is of a replay: name its 'replay' too",
    ),
    (
      json!({ "root": "r", "exit_at_end": true }),
      "'exit_at_end' is of a replay: name its 'replay' too",
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "record": "a.jsonl" }),
      "'replay' and 'record' name the same file",
    ),
    (
      json!({ "root": "r", "spawn": "l", "save_every": 100 }),
      "'save_every' is of a replay: name its 'replay' too",
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "save_every": 0 }),
      "'save_every' counts ticks from 1",
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "record": "b.jsonl", "save_every": 100 }),
      "'save_every' cannot go with 'record'",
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
      json!({ "root": "r", "replay": "a.jsonl", "load": "q.xrfgs" }),
      "'load' cannot go with 'replay': a replay starts as its recording did",
    ),
    (
      json!({ "root": "r", "load": "q.xrfgs", "spawn": "all" }),
      "'spawn' cannot go with 'load': the save names its spawn",
    ),
    (
      json!({ "root": "r", "load": "q.xrfgs", "seed": 7 }),
      "'seed' cannot go with 'load': the save names its seed",
    ),
    (
      json!({ "root": "r", "load": "q.xrfgs", "save_every": 100 }),
      "'save_every' is of a replay: name its 'replay' too",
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
      json!({ "root": "r", "load": long_path }),
      "'load' is 1025 characters long, past the 1024".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": long_name }),
      "'spawn' is 129 characters long, past the 128".to_owned(),
    ),
    (json!({ "root": "r", "spawn": "" }), "'spawn' is empty".to_owned()),
    (
      json!({ "root": "r", "replay": "a.jsonl", "save_every": GameLaunch::MOST_SAVE_EVERY + 1 }),
      "'save_every' 1000001 is past 1000000".to_owned(),
    ),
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
fn draws_a_hidden_window_unless_told_not_to() {
  for (draw_hidden, is_drawn) in [(None, true), (Some(true), true), (Some(false), false)] {
    let mut arguments: Value = json!({ "root": "r" });

    if let Some(draw_hidden) = draw_hidden {
      arguments["draw_hidden"] = json!(draw_hidden);
    }

    let started: GameLaunch = launch(arguments);

    assert_eq!(started.is_drawn_hidden(), is_drawn, "{draw_hidden:?}");
    assert_eq!(
      started.create_command_line().contains(&String::from("--draw-hidden")),
      is_drawn,
      "{draw_hidden:?}"
    );
  }

  assert!(
    GameLaunch::of(&json!({ "root": "r", "draw_hidden": "yes" })).is_err(),
    "a mistyped value is refused"
  );
}

/// Returns a headless verify of `a.jsonl` with `arguments` beside it, as the bridge builds one.
fn headless(arguments: Value) -> GameLaunch {
  let mut line: Value = json!({ "root": "r", "replay": "a.jsonl", "fast_forward": true, "exit_at_end": true });

  if let (Some(line), Some(arguments)) = (line.as_object_mut(), arguments.as_object()) {
    line.extend(arguments.clone());
  }

  GameLaunch {
    is_headless: true,
    ..launch(line)
  }
}

#[test]
fn replays_headless_with_no_option_of_a_window_or_a_bridge_on_its_line() {
  let verified: GameLaunch = headless(json!({ "save_every": 100 }));

  assert_eq!(verified.check(), None);
  assert!(
    !verified.is_drawn_hidden(),
    "a headless game opens no window to draw hidden"
  );
  assert_eq!(
    verified.create_command_line(),
    [
      "--root=r",
      "--replay=a.jsonl",
      "--fast-forward",
      "--exit-at-end",
      "--save-every=100",
      "--headless"
    ]
  );
}

#[test]
fn refuses_beside_a_headless_run_a_preset_settings_or_an_option_of_a_window_in_the_rules_words() {
  for (arguments, refusal) in [
    (
      json!({ "preset": "high" }),
      "'preset' cannot go with 'headless': it reads no settings",
    ),
    (
      json!({ "set": ["view.x=1"] }),
      "'set' cannot go with 'headless': it reads no settings",
    ),
    (
      json!({ "window_input": "off" }),
      "'window_input' cannot go with 'headless': it opens no window",
    ),
    (
      json!({ "draw_hidden": true }),
      "'draw_hidden' cannot go with 'headless': it opens no window",
    ),
    (
      json!({ "paused": true }),
      "'paused' cannot go with 'headless': it replays to its end unheld",
    ),
    (
      json!({ "exit_at_end": false }),
      "'headless' runs a replay to its end: name its 'exit_at_end' too",
    ),
  ] {
    assert_eq!(
      headless(arguments.clone()).check().as_deref(),
      Some(refusal),
      "{arguments}"
    );
  }

  assert_eq!(
    headless(json!({ "draw_hidden": false })).check(),
    None,
    "drawing nothing hidden is a headless run's own"
  );
}

#[test]
fn reads_no_headless_run_from_a_starts_arguments() {
  for name in ["headless", "is_headless"] {
    assert!(
      refuse(json!({ "root": "r", "replay": "a.jsonl", name: true })).contains("unknown field"),
      "{name}"
    );
  }

  assert!(!launch(json!({ "root": "r", "replay": "a.jsonl" })).is_headless);
}
