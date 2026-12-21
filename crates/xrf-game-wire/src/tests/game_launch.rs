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
  let started: GameLaunch = launch(json!({ "root": "C:/Games/stalker", "spawn": "all" }));

  assert_eq!(started, GameLaunch::new("C:/Games/stalker", "all"));
  assert_eq!(started.check(), None);
  assert_eq!(
    started.create_command_line(),
    [
      "start",
      "--root=C:/Games/stalker",
      "--draw-hidden",
      "--mcp",
      "--",
      "all"
    ],
    "no window input passed: the game's own default, on; a hidden window drawn, as an agent captures it anywhere"
  );
}

#[test]
fn opens_the_menu_with_the_root_alone() {
  let opened: GameLaunch = launch(json!({ "root": "C:/Games/stalker", "preset": "high" }));

  assert_eq!(opened.check(), None);
  assert_eq!(
    opened.create_command_line(),
    ["--root=C:/Games/stalker", "--preset=high", "--draw-hidden", "--mcp"]
  );
}

#[test]
fn makes_each_typed_field_the_option_it_names() {
  let started: GameLaunch = launch(json!({
    "root": "C:/Games/stalker",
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
      "start",
      "--root=C:/Games/stalker",
      "--mode=walk",
      "--preset=high",
      "--set=window.mode=windowed",
      "--set=view.shadows.resolution = 2048",
      "--record=C:/runs/walk.jsonl",
      "--paused",
      "--window-input=off",
      "--draw-hidden",
      "--mcp",
      "--",
      "all",
      "7"
    ]
  );
  assert_eq!(
    launch(json!({ "root": "r", "spawn": "l", "mode": "fly", "window_input": "on", "paused": false }))
      .create_command_line(),
    [
      "start",
      "--root=r",
      "--mode=fly",
      "--window-input=on",
      "--draw-hidden",
      "--mcp",
      "--",
      "l"
    ]
  );
}

/// A difficulty is `start`'s last value, after the seed where one is given; any other verb's is the option of its
/// name, for the game to refuse.
#[test]
fn writes_a_starts_difficulty_after_its_seed_in_the_consoles_order() {
  for (arguments, values) in [
    (
      json!({ "root": "r", "spawn": "all", "seed": 7, "difficulty": "veteran" }),
      vec!["all", "7", "veteran"],
    ),
    (
      json!({ "root": "r", "spawn": "all", "difficulty": "veteran" }),
      vec!["all", "veteran"],
    ),
  ] {
    let started: GameLaunch = launch(arguments.clone());
    let line: Vec<String> = started.create_command_line();

    assert_eq!(started.check(), None, "{arguments}");
    assert_eq!(line[line.len() - values.len()..], values, "{arguments}: {line:?}");
    assert!(!line.iter().any(|word| word.starts_with("--difficulty")), "{line:?}");
  }

  assert_eq!(
    launch(json!({ "root": "r", "load": "q.xrfgs", "difficulty": "veteran" })).create_command_line(),
    [
      "load",
      "--root=r",
      "--difficulty=veteran",
      "--draw-hidden",
      "--mcp",
      "--",
      "q.xrfgs"
    ]
  );
}

#[test]
fn starts_a_replay_by_its_recording_alone() {
  let replay: GameLaunch =
    launch(json!({ "root": "C:/Games/stalker", "replay": "C:/runs/walk.jsonl", "paused": true }));

  assert_eq!(replay.check(), None);
  assert_eq!(
    replay.create_command_line(),
    [
      "replay",
      "--root=C:/Games/stalker",
      "--paused",
      "--draw-hidden",
      "--mcp",
      "--",
      "C:/runs/walk.jsonl"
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
      "replay",
      "--root=r",
      "--fast-forward",
      "--exit-at-end",
      "--window-input=off",
      "--draw-hidden",
      "--mcp",
      "--",
      "a.jsonl"
    ]
  );
}

#[test]
fn derives_every_load_again_with_no_cache_on_a_windowed_and_a_headless_line() {
  assert_eq!(
    launch(json!({ "root": "r", "no_cache": true })).create_command_line(),
    ["--root=r", "--no-cache", "--draw-hidden", "--mcp"]
  );
  assert_eq!(
    headless(json!({ "no_cache": true })).create_command_line(),
    ["verify", "--root=r", "--no-cache", "--", "a.jsonl"]
  );
}

#[test]
fn saves_and_loads_a_replays_state_back_every_so_many_ticks() {
  let heavy: GameLaunch = launch(json!({ "root": "r", "replay": "a.jsonl", "save_every": 100 }));

  assert_eq!(heavy.check(), None);
  assert_eq!(
    heavy.create_command_line(),
    [
      "replay",
      "--root=r",
      "--save-every=100",
      "--draw-hidden",
      "--mcp",
      "--",
      "a.jsonl"
    ]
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
      "load",
      "--root=r",
      "--mode=walk",
      "--record=C:/runs/from-quick.jsonl",
      "--paused",
      "--draw-hidden",
      "--mcp",
      "--",
      "C:/runs/quick.xrfgs"
    ]
  );
}

#[test]
fn records_a_replay_again_into_a_new_file() {
  let again: GameLaunch = launch(json!({ "root": "r", "replay": "a.jsonl", "record": "b.jsonl" }));

  assert_eq!(again.check(), None);
  assert_eq!(
    again.create_command_line(),
    [
      "replay",
      "--root=r",
      "--record=b.jsonl",
      "--draw-hidden",
      "--mcp",
      "--",
      "a.jsonl"
    ]
  );
}

#[test]
fn keeps_a_value_starting_with_a_dash_a_value_its_options_own_word_or_after_the_verbs_dashes() {
  let started: GameLaunch = launch(json!({ "root": "--mcp", "spawn": "-all" }));

  assert_eq!(
    started.create_command_line(),
    ["start", "--root=--mcp", "--draw-hidden", "--mcp", "--", "-all"]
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
fn leaves_which_options_go_together_to_the_game_writing_each_the_verb_takes_no_value_for_by_its_own_name() {
  for (arguments, line) in [
    (
      json!({ "root": "r", "replay": "a.jsonl", "record": "a.jsonl" }),
      vec![
        "replay",
        "--root=r",
        "--record=a.jsonl",
        "--draw-hidden",
        "--mcp",
        "--",
        "a.jsonl",
      ],
    ),
    (
      json!({ "root": "r", "seed": 7 }),
      vec!["--root=r", "--seed=7", "--draw-hidden", "--mcp"],
    ),
    (
      json!({ "root": "r", "load": "q.xrfgs", "spawn": "all" }),
      vec![
        "load",
        "--root=r",
        "--spawn=all",
        "--draw-hidden",
        "--mcp",
        "--",
        "q.xrfgs",
      ],
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "load": "q.xrfgs", "spawn": "all", "seed": 7 }),
      vec![
        "replay",
        "--root=r",
        "--spawn=all",
        "--load=q.xrfgs",
        "--seed=7",
        "--draw-hidden",
        "--mcp",
        "--",
        "a.jsonl",
      ],
    ),
    (
      json!({ "root": "r", "replay": "a.jsonl", "save_every": 0 }),
      vec![
        "replay",
        "--root=r",
        "--save-every=0",
        "--draw-hidden",
        "--mcp",
        "--",
        "a.jsonl",
      ],
    ),
  ] {
    let started: GameLaunch = launch(arguments.clone());

    assert_eq!(started.check(), None, "{arguments}");
    assert_eq!(started.create_command_line(), line, "{arguments}");
  }
}

#[test]
fn refuses_arguments_that_do_not_read_as_a_start() {
  for (arguments, refusal) in [
    (json!({ "spawn": "all" }), "missing field `root`"),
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
      json!({ "root": "r", "spawn": "l", "difficulty": long_name }),
      "'difficulty' is 129 characters long, past the 128".to_owned(),
    ),
    (
      json!({ "root": "r", "spawn": "l", "difficulty": " " }),
      "'difficulty' is empty".to_owned(),
    ),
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

#[test]
fn opens_no_window_to_draw_hidden_where_the_game_is_offscreen() {
  assert_eq!(
    launch(json!({ "root": "r", "offscreen": true })).create_command_line(),
    ["--root=r", "--offscreen", "--mcp"]
  );
}

#[test]
fn writes_the_runs_level_only_where_asked_and_no_development_option_by_default() {
  assert_eq!(
    launch(json!({ "root": "r", "spawn": "all", "development": true })).create_command_line(),
    [
      "start",
      "--root=r",
      "--draw-hidden",
      "--development",
      "--mcp",
      "--",
      "all"
    ]
  );
  assert_eq!(
    launch(json!({ "root": "r", "development": false })).create_command_line(),
    ["--root=r", "--draw-hidden", "--no-development", "--mcp"],
    "a release run asked of a development build"
  );
  assert_eq!(
    launch(json!({ "root": "r", "spawn": "all" })).create_command_line(),
    ["start", "--root=r", "--draw-hidden", "--mcp", "--", "all"],
    "unset, the game's own default: the build's level"
  );
  assert_eq!(
    headless(json!({})).create_command_line(),
    ["verify", "--root=r", "--", "a.jsonl"],
    "a headless run takes no level"
  );
  assert_eq!(
    GameLaunch {
      development: Some(true),
      ..headless(json!({}))
    }
    .create_command_line(),
    ["verify", "--root=r", "--", "a.jsonl"],
    "the level is written on a windowed line alone"
  );

  // The menu, a load and a replay write no development option an agent did not ask for.
  for arguments in [
    json!({ "root": "r" }),
    json!({ "root": "r", "load": "q.xrfgs" }),
    json!({ "root": "r", "replay": "a.jsonl" }),
  ] {
    let line: Vec<String> = launch(arguments.clone()).create_command_line();

    assert!(
      line
        .iter()
        .all(|word| !word.starts_with("--mode") && word != "--paused" && !word.ends_with("development")),
      "{arguments}: {line:?}"
    );
  }

  assert!(
    GameLaunch::of(&json!({ "root": "r", "development": "yes" })).is_err(),
    "a mistyped level is refused"
  );
}

/// Returns a headless verify of `a.jsonl` with `arguments` beside it, as the bridge builds one.
fn headless(arguments: Value) -> GameLaunch {
  let mut line: Value = json!({ "root": "r", "replay": "a.jsonl" });

  if let (Some(line), Some(arguments)) = (line.as_object_mut(), arguments.as_object()) {
    line.extend(arguments.clone());
  }

  GameLaunch {
    is_headless: true,
    ..launch(line)
  }
}

#[test]
fn verifies_headless_with_no_option_of_a_window_or_a_bridge_on_its_line() {
  let verified: GameLaunch = headless(json!({ "save_every": 100 }));

  assert_eq!(verified.check(), None);
  assert!(
    !verified.is_drawn_hidden(),
    "a headless game opens no window to draw hidden"
  );
  assert_eq!(
    verified.create_command_line(),
    ["verify", "--root=r", "--save-every=100", "--", "a.jsonl"]
  );
}

#[test]
fn writes_beside_a_headless_run_what_the_game_judges_and_draws_nothing_hidden_unless_told_to() {
  assert_eq!(
    headless(json!({ "preset": "high", "draw_hidden": true })).create_command_line(),
    ["verify", "--root=r", "--preset=high", "--draw-hidden", "--", "a.jsonl"],
    "the game refuses a preset and a hidden window beside verify, not the wire"
  );
  assert!(
    !headless(json!({ "draw_hidden": false }))
      .create_command_line()
      .contains(&String::from("--draw-hidden")),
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
