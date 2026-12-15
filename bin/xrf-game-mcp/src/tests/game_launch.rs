use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use xrf_game_wire::{GameDescription, GameLaunch, GameLaunchMode, GameLaunchOptionDescription, GameLaunchWindowInput};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_failure::GameFailure;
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
fn refuses_a_value_past_its_bound_before_any_process_starts_and_leaves_contradictions_to_the_game() {
  // An executable that does not exist: a start that reached it would fail as one that cannot start.
  let mut bridge: GameBridge =
    GameBridge::new(PathBuf::from("no-such-game.exe"), GameLogs::new(Vec::new()), Vec::new());
  let refusal: String = bridge
    .start(&GameLaunch {
      seed: Some(GameLaunch::MOST_SEED + 1),
      ..GameLaunch::new("r", "l")
    })
    .expect_err("refused")
    .to_string();

  assert!(refusal.starts_with(GameFailure::BRIDGE), "{refusal}");
  assert!(!refusal.contains("cannot start"), "no process was started: {refusal}");

  for launch in [
    GameLaunch::new("r", "l"),
    GameLaunch {
      record: Some(String::from("a.jsonl")),
      replay: Some(String::from("a.jsonl")),
      spawn: None,
      ..GameLaunch::new("r", "l")
    },
  ] {
    assert!(
      bridge
        .start(&launch)
        .expect_err("no such game")
        .to_string()
        .contains("cannot start"),
      "a start in bounds reaches the executable, the judge of what goes together: {launch:?}"
    );
  }
}

#[test]
fn writes_each_option_and_enumerated_value_the_games_pinned_description_takes() {
  let pinned: GameDescription = serde_json::from_slice(
    &fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../xrf-game/src/tests/snapshots/game_description.json"))
      .expect("the game's pinned description"),
  )
  .expect("a description");
  let described: Vec<&GameLaunchOptionDescription> = pinned.launch.options.iter().collect();
  // Every field set once, each enumerated value in a start of its own, windowed (`--mcp` added) and headless.
  let mut launches: Vec<GameLaunch> = vec![
    GameLaunch {
      load: Some(String::from("q.xrfgs")),
      seed: Some(7),
      replay: Some(String::from("a.jsonl")),
      record: Some(String::from("b.jsonl")),
      is_paused: true,
      is_fast_forward: true,
      is_exit_at_end: true,
      save_every: Some(100),
      preset: Some(String::from("high")),
      sets: vec![String::from("view.x=1")],
      draw_hidden: Some(true),
      ..GameLaunch::new("r", "all")
    },
    GameLaunch {
      is_headless: true,
      ..GameLaunch::new("r", "all")
    },
  ];

  launches.extend(read_variants::<GameLaunchMode>().into_iter().map(|mode| GameLaunch {
    mode: Some(mode),
    ..GameLaunch::new("r", "all")
  }));
  launches.extend(
    read_variants::<GameLaunchWindowInput>()
      .into_iter()
      .map(|window_input| GameLaunch {
        window_input: Some(window_input),
        ..GameLaunch::new("r", "all")
      }),
  );

  for launch in &launches {
    let mut line: Vec<String> = launch.create_command_line();

    if !launch.is_headless {
      line.push(String::from("--mcp"));
    }

    for word in &line {
      let (name, value): (&str, Option<&str>) = match word.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (word.as_str(), None),
      };
      let option: &GameLaunchOptionDescription = described
        .iter()
        .find(|option| format!("--{}", option.name) == name)
        .unwrap_or_else(|| panic!("the game describes no {name}"));

      assert_eq!(option.is_flag, value.is_none(), "{word}: a flag takes no value");

      if let Some(value) = value
        && !option.possible_values.is_empty()
      {
        assert!(
          option.possible_values.iter().any(|possible| possible == value),
          "{word}: the game takes {:?}",
          option.possible_values
        );
      }
    }
  }
}

/// Returns every variant of `T` serde reads, by the names its error lists for an unknown one.
fn read_variants<T: DeserializeOwned>() -> Vec<T> {
  let refusal: String = serde_json::from_value::<T>(json!("no-such-variant"))
    .err()
    .expect("an unknown variant is refused")
    .to_string();
  let listed: &str = refusal.split_once("expected ").map_or("", |(_, listed)| listed);

  listed
    .split('`')
    .skip(1)
    .step_by(2)
    .map(|name| serde_json::from_value::<T>(json!(name)).expect("a listed variant reads"))
    .collect()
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
