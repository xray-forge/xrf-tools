use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use xrf_game_wire::{
  GameDescription, GameLaunch, GameLaunchMode, GameLaunchOptionDescription, GameLaunchVerbDescription,
  GameLaunchWindowInput,
};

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
fn writes_each_verb_option_and_enumerated_value_the_games_pinned_description_takes() {
  let pinned: GameDescription = serde_json::from_slice(
    &fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../xrf-game/src/tests/snapshots/game_description.json"))
      .expect("the game's pinned description"),
  )
  .expect("a description");
  // Every field each verb takes set once, each enumerated value in a start of its own, each verb and the menu.
  let mut launches: Vec<GameLaunch> = vec![
    GameLaunch {
      root: String::from("r"),
      mode: Some(GameLaunchMode::Fly),
      preset: Some(String::from("high")),
      sets: vec![String::from("view.x=1")],
      ..GameLaunch::default()
    },
    GameLaunch {
      seed: Some(7),
      record: Some(String::from("b.jsonl")),
      is_paused: true,
      preset: Some(String::from("high")),
      sets: vec![String::from("view.x=1")],
      draw_hidden: Some(true),
      development: Some(true),
      ..GameLaunch::new("r", "all")
    },
    GameLaunch {
      root: String::from("r"),
      load: Some(String::from("q.xrfgs")),
      record: Some(String::from("b.jsonl")),
      is_paused: true,
      development: Some(false),
      ..GameLaunch::default()
    },
    GameLaunch {
      root: String::from("r"),
      development: Some(false),
      ..GameLaunch::default()
    },
    GameLaunch {
      root: String::from("r"),
      replay: Some(String::from("a.jsonl")),
      record: Some(String::from("b.jsonl")),
      is_paused: true,
      is_fast_forward: true,
      is_exit_at_end: true,
      ..GameLaunch::default()
    },
    GameLaunch {
      root: String::from("r"),
      replay: Some(String::from("a.jsonl")),
      save_every: Some(100),
      ..GameLaunch::default()
    },
    GameLaunch {
      root: String::from("r"),
      replay: Some(String::from("a.jsonl")),
      record: Some(String::from("b.jsonl")),
      is_headless: true,
      ..GameLaunch::default()
    },
    GameLaunch {
      root: String::from("r"),
      replay: Some(String::from("a.jsonl")),
      save_every: Some(100),
      is_headless: true,
      ..GameLaunch::default()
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

  // A start's difficulty is named by the values the game lists for it, after a seed and alone.
  let difficulties: Vec<String> = pinned
    .launch
    .verbs
    .iter()
    .find(|verb| verb.name == GameLaunch::START_VERB)
    .and_then(|verb| verb.arguments.iter().find(|argument| argument.name == "difficulty"))
    .map(|argument| argument.possible_values.clone())
    .unwrap_or_default();

  assert!(!difficulties.is_empty(), "the game lists its difficulties");

  launches.extend(difficulties.into_iter().flat_map(|difficulty| {
    [None, Some(7)].map(|seed| GameLaunch {
      seed,
      difficulty: Some(difficulty.clone()),
      ..GameLaunch::new("r", "all")
    })
  }));

  for launch in &launches {
    let line: Vec<String> = launch.create_command_line();
    let (verb, words): (Option<&GameLaunchVerbDescription>, &[String]) =
      match pinned.launch.verbs.iter().find(|verb| line.first() == Some(&verb.name)) {
        Some(verb) => (Some(verb), &line[1..]),
        None => (None, line.as_slice()),
      };
    let (options, arguments): (&[GameLaunchOptionDescription], &[GameLaunchOptionDescription]) = match verb {
      Some(verb) => (&verb.options, &verb.arguments),
      None => (&pinned.launch.options, &[]),
    };
    let (named, values): (&[String], &[String]) = match words.iter().position(|word| word == "--") {
      Some(at) => (&words[..at], &words[at + 1..]),
      None => (words, &[]),
    };

    for word in named {
      let (name, value): (&str, Option<&str>) = match word.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (word.as_str(), None),
      };
      let option: &GameLaunchOptionDescription = options
        .iter()
        .find(|option| format!("--{}", option.name) == name)
        .unwrap_or_else(|| panic!("the game describes no {name} for {line:?}"));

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

    // Each value goes to the next argument that may take it, one listing its values only by one of them, an optional
    // argument passed over where it may not; the game reads a verb's values as the console reads its words.
    let mut at: usize = 0;

    for value in values {
      let taken: usize = arguments
        .iter()
        .enumerate()
        .skip(at)
        .find(|(_, argument)| argument.possible_values.is_empty() || argument.possible_values.contains(value))
        .map(|(index, _)| index)
        .unwrap_or_else(|| panic!("{line:?}: no argument of {arguments:?} takes '{value}'"));

      assert!(
        arguments[at..taken].iter().all(|argument| !argument.is_required),
        "{line:?}: '{value}' passes over a needed argument"
      );

      at = taken + 1;
    }

    assert!(
      arguments.iter().skip(at).all(|argument| !argument.is_required),
      "{line:?}: every argument the verb needs is written"
    );
  }

  let verbs: Vec<String> = launches
    .iter()
    .filter_map(|launch| launch.create_command_line().into_iter().next())
    .filter(|first| !first.starts_with('-'))
    .collect();

  for verb in ["start", "load", "replay", "verify"] {
    assert!(verbs.iter().any(|written| written == verb), "{verb} is written");
  }

  for level in ["--development", "--no-development"] {
    assert!(
      launches
        .iter()
        .any(|launch| launch.create_command_line().iter().any(|word| word == level)),
      "{level} is written"
    );
  }
}

/// `game_start` writes the options an agent asked for and none else: no development option a release run would refuse,
/// and the run's level only where `development` names it.
#[test]
fn starts_with_no_development_option_an_agent_did_not_ask_for() {
  let line = |arguments: Value| {
    GameLaunch::of(&arguments)
      .expect("the arguments read")
      .create_command_line()
  };

  assert_eq!(
    line(json!({ "root": "r", "spawn": "all" })),
    ["start", "--root=r", "--draw-hidden", "--mcp", "--", "all"]
  );
  assert_eq!(
    line(json!({ "root": "r", "spawn": "all", "development": false, "paused": true })),
    [
      "start",
      "--root=r",
      "--paused",
      "--draw-hidden",
      "--no-development",
      "--mcp",
      "--",
      "all"
    ],
    "asked for together, the game refuses them, not the bridge"
  );
  assert_eq!(
    line(json!({ "root": "r", "development": true })),
    ["--root=r", "--draw-hidden", "--development", "--mcp"]
  );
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
    ["verify", "--root=r", "--save-every=100", "--", "a.jsonl"]
  );
  assert_eq!(
    verify_line(&json!({ "root": "r", "replay": "a.jsonl", "headless": true })),
    ["verify", "--root=r", "--", "a.jsonl"]
  );
}

#[test]
fn verifies_a_replay_windowed_with_window_input_off_as_before_when_headless_is_false() {
  assert_eq!(
    verify_line(&json!({ "root": "r", "replay": "a.jsonl", "headless": false, "preset": "high", "set": ["view.x=1"] })),
    [
      "replay",
      "--root=r",
      "--preset=high",
      "--set=view.x=1",
      "--fast-forward",
      "--exit-at-end",
      "--window-input=off",
      "--draw-hidden",
      "--mcp",
      "--",
      "a.jsonl"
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
