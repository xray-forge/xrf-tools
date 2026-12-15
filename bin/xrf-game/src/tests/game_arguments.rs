use std::path::PathBuf;

use clap::Parser;
use clap::error::ErrorKind;
use serde_json::{Value, json};
use xrf_game_contract::Difficulty;
use xrf_game_state::{GameLoadRequest, GameLoadSource, GameRecordingRequest, GameRules};
use xrf_game_wire::GameLaunch;
use xrf_testing::SnapshotFile;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;

/// Parses the command line `words`.
fn parse(words: &[&str]) -> GameArguments {
  GameArguments::try_parse_from(words).expect("the command line reads")
}

#[test]
fn names_each_start_option_to_the_rules_the_bridge_applies() {
  // Each command line beside the `game_start` naming the same options: both are judged by one rule set.
  for (words, arguments) in [
    (
      vec!["--replay", "a.jsonl", "--start", "all"],
      json!({ "replay": "a.jsonl", "spawn": "all" }),
    ),
    (
      vec!["--replay", "a.jsonl", "--mode", "walk"],
      json!({ "replay": "a.jsonl", "mode": "walk" }),
    ),
    (
      vec!["--replay", "a.jsonl", "--seed", "7"],
      json!({ "replay": "a.jsonl", "seed": 7 }),
    ),
    (
      vec!["--replay", "a.jsonl", "--record", "a.jsonl"],
      json!({ "replay": "a.jsonl", "record": "a.jsonl" }),
    ),
    (
      vec!["--replay", "a.jsonl", "--record", "b.jsonl"],
      json!({ "replay": "a.jsonl", "record": "b.jsonl" }),
    ),
    (
      vec!["--replay", "a.jsonl", "--fast-forward", "--exit-at-end", "--paused"],
      json!({ "replay": "a.jsonl", "fast_forward": true, "exit_at_end": true, "paused": true }),
    ),
    (
      vec!["--replay", "a.jsonl", "--save-every", "100"],
      json!({ "replay": "a.jsonl", "save_every": 100 }),
    ),
    (
      vec!["--replay", "a.jsonl", "--save-every", "0"],
      json!({ "replay": "a.jsonl", "save_every": 0 }),
    ),
    (
      vec!["--replay", "a.jsonl", "--record", "b.jsonl", "--save-every", "100"],
      json!({ "replay": "a.jsonl", "record": "b.jsonl", "save_every": 100 }),
    ),
    (
      vec!["--replay", "a.jsonl", "--load", "q.xrfgs"],
      json!({ "replay": "a.jsonl", "load": "q.xrfgs" }),
    ),
    (
      vec!["--load", "q.xrfgs", "--start", "all"],
      json!({ "load": "q.xrfgs", "spawn": "all" }),
    ),
    (
      vec!["--load", "q.xrfgs", "--seed", "7"],
      json!({ "load": "q.xrfgs", "seed": 7 }),
    ),
    (
      vec!["--load", "q.xrfgs", "--record", "b.jsonl", "--paused", "--mode", "walk"],
      json!({ "load": "q.xrfgs", "record": "b.jsonl", "paused": true, "mode": "walk" }),
    ),
    (vec!["--save-every", "100"], json!({ "save_every": 100 })),
    (vec!["--fast-forward"], json!({ "fast_forward": true })),
    (vec!["--exit-at-end"], json!({ "exit_at_end": true })),
    (vec!["--seed", "7"], json!({ "seed": 7 })),
    (vec!["--record", "b.jsonl"], json!({ "record": "b.jsonl" })),
    (vec!["--paused"], json!({ "paused": true })),
    (
      vec!["--start", "all", "--seed", "7", "--paused"],
      json!({ "spawn": "all", "seed": 7, "paused": true }),
    ),
  ] {
    let mut launch: Value = arguments;

    launch["root"] = json!("r");

    let bridge: Option<String> = GameLaunch::of(&launch).expect("the arguments read").check();
    let game: Option<String> = parse(&[["xrf-game", "--root", "r"].as_slice(), &words].concat()).check();

    assert_eq!(game, bridge, "{words:?}");
  }

  assert_eq!(
    parse(&["xrf-game", "--root", "r", "--fast-forward"]).check().as_deref(),
    Some("'fast_forward' is of a replay: name its 'replay' too")
  );
  assert!(
    parse(&["xrf-game", "--root", "r", "--replay", "a.jsonl", "--start", "all"])
      .read_start()
      .is_err_and(|error| error.to_string().contains("'spawn' cannot go with 'replay'")),
    "refused before the recording is read"
  );
}

#[test]
fn opens_a_save_named_by_its_file_and_says_which_file_does_not_read() {
  let missing: String = parse(&[
    "xrf-game",
    "--root",
    "r",
    "--load",
    "missing.xrfgs",
    "--record",
    "b.jsonl",
  ])
  .read_start()
  .expect_err("no such save")
  .to_string();

  assert!(missing.contains("the save 'missing.xrfgs' cannot be read"), "{missing}");
}

#[test]
fn starts_no_game_unless_a_spawn_is_named_and_the_named_one_with_its_seed() {
  assert!(
    parse(&["xrf-game", "--root", "r"])
      .read_start()
      .expect("the menu opens")
      .is_none()
  );

  let request: GameLoadRequest = parse(&["xrf-game", "--root", "r", "--start", "all", "--seed", "7"])
    .read_start()
    .expect("the start reads")
    .expect("a game starts");

  assert_eq!(request.spawn, "all");
  assert_eq!(request.game, GameLoadSource::new_game(Some(7), GameRules::default()));
  assert_eq!(request.recording, None::<GameRecordingRequest>);
}

/// A replay starts the game its recording's header names: its spawn, mode, seed and rules.
#[test]
fn starts_a_replay_as_the_game_its_header_names_with_its_rules() {
  let file: PathBuf = std::env::temp_dir().join(format!("xrf-game-arguments-replay-{}.jsonl", std::process::id()));

  std::fs::write(
    &file,
    concat!(
      r#"{"kind":"header","version":1,"spawn":"all","spawn_guid":"e08f2bd6-0991-7e8a-401f-acbc743ded58","seed":7,"#,
      r#""rules":{"difficulty":"veteran"},"mode":"walk","tick_rate":100}"#
    ),
  )
  .expect("the recording is written");

  let path: String = file.display().to_string();
  let request: Option<GameLoadRequest> = parse(&["xrf-game", "--root", "r", "--replay", &path])
    .read_start()
    .expect("the replay's start reads");

  std::fs::remove_file(&file).expect("the recording is removed");

  let request: GameLoadRequest = request.expect("a game starts");

  assert_eq!(request.spawn, "all");
  assert_eq!(
    request.game,
    GameLoadSource::New {
      seed: 7,
      rules: GameRules {
        difficulty: Difficulty::Veteran
      },
    }
  );
}

#[test]
fn plays_the_named_root_or_else_the_directory_holding_the_executable() {
  assert_eq!(
    parse(&["xrf-game", "--root", "r"]).read_tree().expect("the root reads"),
    PathBuf::from("r")
  );
  assert_eq!(
    parse(&["xrf-game"])
      .read_tree()
      .expect("the executable's directory reads"),
    std::env::current_exe()
      .expect("the test executable is known")
      .parent()
      .expect("the test executable sits in a directory")
  );
}

#[test]
fn exports_shaders_to_the_named_directory_or_else_under_the_tree() {
  assert_eq!(
    parse(&["xrf-game", "--root", "r"]).read_shader_export().expect("reads"),
    None
  );
  assert_eq!(
    parse(&["xrf-game", "--export-shaders", "out"])
      .read_shader_export()
      .expect("reads"),
    Some(PathBuf::from("out"))
  );
  assert_eq!(
    parse(&["xrf-game", "--root", "r", "--export-shaders"])
      .read_shader_export()
      .expect("reads"),
    Some(PathBuf::from("r").join("gamedata").join("shaders").join("xrf"))
  );
}

#[test]
fn refuses_a_start_that_names_no_spawn_of_the_spawns_directory() {
  for spawn in ["../all", "all.spawn", "C:all", "spawns\\all"] {
    assert!(
      parse(&["xrf-game", "--root", "r", "--start", spawn])
        .read_start()
        .is_err(),
      "{spawn}"
    );
  }
}

#[test]
fn takes_a_run_as_attended_unless_a_bridge_a_replay_to_its_end_or_a_shader_export_starts_it() {
  for (words, is_attended) in [
    (vec!["xrf-game"], true),
    (vec!["xrf-game", "--start", "all", "--listen"], true),
    (vec!["xrf-game", "--mcp"], false),
    (vec!["xrf-game", "--replay", "a.jsonl", "--exit-at-end"], false),
    (vec!["xrf-game", "--export-shaders"], false),
  ] {
    assert_eq!(parse(&words).is_attended(), is_attended, "{words:?}");
  }
}

#[test]
fn draws_a_hidden_window_as_the_bridge_starts_the_game_unless_it_is_told_not_to() {
  for (arguments, is_drawn) in [
    (json!({ "root": "r" }), true),
    (json!({ "root": "r", "draw_hidden": true }), true),
    (json!({ "root": "r", "draw_hidden": false }), false),
  ] {
    let launch: GameLaunch = GameLaunch::of(&arguments).expect("the arguments read");
    let words: Vec<String> = ["xrf-game".to_string()]
      .into_iter()
      .chain(launch.create_command_line())
      .collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();

    assert_eq!(parse(&words).draw_hidden, is_drawn, "{arguments}");
  }

  assert!(!parse(&["xrf-game"]).draw_hidden, "a player's run draws nothing hidden");
}

/// The words of a headless run replaying `a.jsonl` to its end, before the options a test adds.
const HEADLESS: [&str; 7] = [
  "xrf-game",
  "--root",
  "r",
  "--headless",
  "--replay",
  "a.jsonl",
  "--exit-at-end",
];

#[test]
fn takes_a_headless_replay_to_its_end_fast_forwarded_recorded_again_or_saved_along_the_way() {
  for words in [
    vec![],
    vec!["--fast-forward"],
    vec!["--record", "b.jsonl"],
    vec!["--save-every", "100"],
  ] {
    assert_eq!(
      parse(&[HEADLESS.as_slice(), &words].concat()).check(),
      None,
      "{words:?}"
    );
  }
}

#[test]
fn refuses_beside_a_headless_run_each_option_of_a_window_a_bridge_the_settings_or_a_pause_in_the_wires_words() {
  for (words, refusal) in [
    (vec!["--mcp"], "'mcp' cannot go with 'headless': it serves no bridge"),
    (
      vec!["--listen"],
      "'listen' cannot go with 'headless': it serves no bridge",
    ),
    (
      vec!["--paused"],
      "'paused' cannot go with 'headless': it replays to its end unheld",
    ),
    (
      vec!["--window-input", "on"],
      "'window_input' cannot go with 'headless': it opens no window",
    ),
    (
      vec!["--draw-hidden"],
      "'draw_hidden' cannot go with 'headless': it opens no window",
    ),
    (
      vec!["--preset", "ultra"],
      "'preset' cannot go with 'headless': it reads no settings",
    ),
    (
      vec!["--set", "view.shadows.resolution=2048"],
      "'set' cannot go with 'headless': it reads no settings",
    ),
    (
      vec!["--export-shaders"],
      "'export_shaders' cannot go with 'headless': it draws nothing",
    ),
  ] {
    assert_eq!(
      parse(&[HEADLESS.as_slice(), &words].concat()).check().as_deref(),
      Some(refusal),
      "{words:?}"
    );
  }
}

#[test]
fn needs_beside_a_headless_run_a_replay_and_its_end_in_the_wires_words() {
  assert_eq!(
    parse(&["xrf-game", "--root", "r", "--headless", "--exit-at-end"])
      .check()
      .as_deref(),
    Some("'headless' is of a replay: name its 'replay' too")
  );
  assert_eq!(
    parse(&["xrf-game", "--root", "r", "--headless", "--replay", "a.jsonl"])
      .check()
      .as_deref(),
    Some("'headless' runs a replay to its end: name its 'exit_at_end' too")
  );
  assert!(
    parse(&["xrf-game", "--root", "r", "--headless"])
      .read_start()
      .is_err_and(|error| error.to_string().contains("'headless' is of a replay")),
    "refused before any file is read"
  );
}

#[test]
fn takes_a_headless_run_as_unattended() {
  assert!(!parse(&["xrf-game", "--headless"]).is_attended());
  assert!(!parse(&HEADLESS).is_attended());
}

#[test]
fn sees_window_input_named_on_as_named_and_plays_it_on_unless_named() {
  assert_eq!(parse(&["xrf-game"]).window_input, None);
  assert_eq!(
    parse(&["xrf-game", "--window-input", "on"]).window_input,
    Some(GameWindowInputArgument::On)
  );
  assert_eq!(parse(&["xrf-game"]).read_window_input(), GameWindowInputArgument::On);
  assert_eq!(
    parse(&["xrf-game", "--window-input", "off"]).read_window_input(),
    GameWindowInputArgument::Off
  );
}

#[test]
fn keeps_the_help_clap_prints_for_the_command_line_as_its_snapshot() {
  let help: clap::Error = GameArguments::try_parse_from(["xrf-game", "--help"]).expect_err("help is no command line");

  assert_eq!(help.kind(), ErrorKind::DisplayHelp);
  SnapshotFile::new(
    concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/snapshots/game_help.txt"),
    help.to_string(),
  )
  .keep();
}
