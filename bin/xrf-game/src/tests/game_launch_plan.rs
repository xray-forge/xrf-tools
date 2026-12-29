use std::num::NonZeroU64;
use std::path::{Path, PathBuf};

use clap::Parser;
use clap::error::ErrorKind;
use serde_json::{Value, json};
use xrf_collections::BTreeMap;
use xrf_game_contract::Difficulty;
use xrf_game_inventory::LoadoutChoice;
use xrf_game_movement::MovementMode;
use xrf_game_objects::EntityName;
use xrf_game_platform::PlatformDisplay;
use xrf_game_server::{GameLoadRequest, GameLoadSource, GameRecordingRequest};
use xrf_game_state::{GameRules, NewGame, NewGameOptions};
use xrf_game_wire::GameLaunch;
use xrf_testing::{GeneratedResources, SnapshotFile};

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_development_arguments::GameDevelopmentArguments;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::launch::game_console_plan::GameConsolePlan;
use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_launch_plan::GameLaunchPlan;
use crate::launch::game_launch_run::GameLaunchRun;
use crate::launch::game_replay_mode::GameReplayMode;
use crate::launch::game_replay_plan::GameReplayPlan;
use crate::launch::game_tree_options::GameTreeOptions;
use crate::launch::windowed::game_launch_endpoint::GameLaunchEndpoint;
use crate::launch::windowed::game_window_options::GameWindowOptions;
use crate::launch::windowed::game_windowed_plan::GameWindowedPlan;
use crate::launch::windowed::game_windowed_start::GameWindowedStart;

fn plan(words: &[&str]) -> GameLaunchPlan {
  GameLaunchPlan::read(GameArguments::try_parse_from(words).expect("the command line reads")).expect("the plan reads")
}

fn run(words: &[&str]) -> GameLaunchRun {
  match plan(words) {
    GameLaunchPlan::Run(run) => run,
    GameLaunchPlan::Answer(answer) => panic!("{words:?} asks for {answer:?}, not a run"),
  }
}

fn windowed(words: &[&str]) -> GameWindowedPlan {
  match run(words) {
    GameLaunchRun::Windowed(plan) => plan,
    run => panic!("{words:?} asks for {run:?}, not a window"),
  }
}

fn tree(root: Option<&str>) -> GameTreeOptions {
  GameTreeOptions {
    root: root.map(PathBuf::from),
    is_caching: true,
  }
}

fn refuse(words: &[&str]) -> String {
  GameLaunchPlan::read(
    GameArguments::try_parse_from([["xrf-game"].as_slice(), words].concat()).expect("the command line reads"),
  )
  .expect_err("the plan is refused")
}

fn refuse_parse(words: &[&str]) -> ErrorKind {
  GameArguments::try_parse_from([["xrf-game"].as_slice(), words].concat())
    .expect_err("the command line is refused")
    .kind()
}

#[test]
fn refuses_the_values_that_cannot_go_together_in_the_words_a_bridges_start_names_them_by() {
  for verb in ["replay", "verify"] {
    for (words, refusal) in [
      (
        vec!["a.jsonl", "--record", "a.jsonl"],
        "'replay' and 'record' name the same file: a replay is recorded again into a new file",
      ),
      (vec!["a.jsonl", "--save-every", "0"], "'save_every' counts ticks from 1"),
      (
        vec!["a.jsonl", "--record", "b.jsonl", "--save-every", "100"],
        "'save_every' cannot go with 'record': a replay recorded again takes any digest, so its saves would prove \
         nothing",
      ),
    ] {
      assert_eq!(
        refuse(&[&[verb], words.as_slice()].concat()),
        refusal,
        "{verb} {words:?}"
      );
    }
  }
}

#[test]
fn refuses_by_its_verb_each_option_the_run_does_not_serve() {
  for words in [
    vec!["--seed", "7"],
    vec!["--record", "b.jsonl"],
    vec!["--paused"],
    vec!["--fast-forward"],
    vec!["--exit-at-end"],
    vec!["--save-every", "100"],
    vec!["start", "all", "--fast-forward"],
    vec!["start", "all", "--save-every", "100"],
    vec!["load", "q.xrfgs", "--seed", "7"],
    vec!["load", "q.xrfgs", "--exit-at-end"],
    vec!["replay", "a.jsonl", "--mode", "walk"],
    vec!["replay", "a.jsonl", "--seed", "7"],
    vec!["replay", "a.jsonl", "all"],
    vec!["verify", "a.jsonl", "--fast-forward"],
    vec!["verify", "a.jsonl", "--exit-at-end"],
    vec!["verify", "a.jsonl", "--paused"],
    vec!["verify", "a.jsonl", "--mode", "walk"],
    vec!["export-shaders", "--record", "b.jsonl"],
    vec!["help", "--root", "r"],
  ] {
    assert!(
      matches!(
        refuse_parse(&words),
        ErrorKind::UnknownArgument | ErrorKind::ArgumentConflict
      ),
      "{words:?}"
    );
  }
}

#[test]
fn refuses_beside_a_verb_with_no_window_each_option_of_a_window_a_bridge_or_the_settings() {
  for verb in [
    vec!["verify", "a.jsonl"],
    vec!["validate-configs"],
    vec!["export-shaders"],
  ] {
    for words in [
      vec!["--mcp"],
      vec!["--listen"],
      vec!["--window-input", "on"],
      vec!["--draw-hidden"],
      vec!["--preset", "ultra"],
      vec!["--set", "view.shadows.resolution=2048"],
      vec!["--development"],
      vec!["--no-development"],
    ] {
      assert_eq!(
        refuse_parse(&[verb.as_slice(), &words].concat()),
        ErrorKind::UnknownArgument,
        "{verb:?} {words:?}"
      );
    }
  }
}

#[test]
fn refuses_an_option_of_the_bare_command_line_before_a_verb_and_a_verb_it_does_not_know() {
  for words in [
    vec!["--mcp", "verify", "a.jsonl"],
    vec!["--root", "r", "start", "all"],
    vec!["--mode", "fly", "help"],
  ] {
    assert_eq!(refuse_parse(&words), ErrorKind::ArgumentConflict, "{words:?}");
  }

  assert_eq!(refuse_parse(&["no-such-verb"]), ErrorKind::InvalidSubcommand);
  assert_eq!(refuse_parse(&["verify"]), ErrorKind::MissingRequiredArgument);
}

#[test]
fn verifies_a_replay_fast_forwarded_to_its_end_recorded_again_or_saved_along_the_way() {
  for (words, mode) in [
    (vec![], GameReplayMode::Compare),
    (
      vec!["--record", "b.jsonl"],
      GameReplayMode::RecordAgain(PathBuf::from("b.jsonl")),
    ),
    (
      vec!["--save-every", "100"],
      GameReplayMode::SaveEvery(NonZeroU64::new(100).expect("not zero")),
    ),
  ] {
    assert_eq!(
      run(&[["xrf-game", "verify", "a.jsonl", "--root", "r"].as_slice(), &words].concat()),
      GameLaunchRun::Verify {
        tree: tree(Some("r")),
        replay: GameReplayPlan {
          file: PathBuf::from("a.jsonl"),
          mode,
          is_fast_forward: true,
        },
      },
      "{words:?}"
    );
  }
}

#[test]
fn reads_each_windowed_run_with_its_window_and_the_endpoint_mcp_wins() {
  let window: GameWindowOptions = GameWindowOptions::default();
  let developing: GameWindowOptions = GameWindowOptions {
    is_development: true,
    ..GameWindowOptions::default()
  };

  assert_eq!(
    windowed(&["xrf-game"]),
    GameWindowedPlan {
      tree: tree(None),
      start: GameWindowedStart::Menu {
        mode: MovementMode::Walk,
      },
      window,
    }
  );
  assert_eq!(
    windowed(&["xrf-game", "--root", "r", "--mode", "fly", "--development"]),
    GameWindowedPlan {
      tree: tree(Some("r")),
      start: GameWindowedStart::Menu {
        mode: MovementMode::Fly,
      },
      window: developing.clone(),
    }
  );
  assert_eq!(
    windowed(&[
      "xrf-game",
      "start",
      "all",
      "7",
      "--paused",
      "--mode",
      "fly",
      "--development"
    ]),
    GameWindowedPlan {
      tree: tree(None),
      start: GameWindowedStart::Start {
        options: NewGameOptions {
          spawn: Some(String::from("all")),
          seed: Some(7),
          ..NewGameOptions::default()
        },
        record: None,
        is_paused: true,
        mode: MovementMode::Fly,
      },
      window: developing.clone(),
    }
  );
  assert_eq!(
    windowed(&[
      "xrf-game",
      "load",
      "q.xrfgs",
      "--record",
      "b.jsonl",
      "--paused",
      "--mode",
      "walk",
      "--development"
    ]),
    GameWindowedPlan {
      tree: tree(None),
      start: GameWindowedStart::Load {
        file: PathBuf::from("q.xrfgs"),
        record: Some(PathBuf::from("b.jsonl")),
        is_paused: true,
        mode: MovementMode::Walk,
      },
      window: developing,
    }
  );
  assert_eq!(
    windowed(&[
      "xrf-game",
      "replay",
      "a.jsonl",
      "--fast-forward",
      "--exit-at-end",
      "--paused",
      "--mcp",
      "--listen",
      "--window-input",
      "off",
      "--draw-hidden",
      "--preset",
      "ultra",
      "--set",
      "view.x=1",
      "--development"
    ]),
    GameWindowedPlan {
      tree: tree(None),
      start: GameWindowedStart::Replay {
        replay: GameReplayPlan {
          file: PathBuf::from("a.jsonl"),
          mode: GameReplayMode::Compare,
          is_fast_forward: true,
        },
        is_exit_at_end: true,
        is_paused: true,
      },
      window: GameWindowOptions {
        endpoint: Some(GameLaunchEndpoint::Streams),
        window_input: GameWindowInputArgument::Off,
        is_drawn_hidden: true,
        display: PlatformDisplay::Desktop,
        preset: Some("ultra".parse().expect("a preset")),
        sets: vec![String::from("view.x=1")],
        is_development: true,
      },
    }
  );
  assert_eq!(
    windowed(&["xrf-game", "--listen"]).window.endpoint,
    Some(GameLaunchEndpoint::Listen)
  );
}

#[test]
fn answers_the_help_verb_checks_configs_and_exports_shaders_and_docs_as_verbs_of_their_own() {
  assert_eq!(
    run(&["xrf-game", "validate-configs", "--json", "--root", "r"]),
    GameLaunchRun::ValidateConfigs {
      tree: tree(Some("r")),
      is_json: true,
    }
  );
  assert_eq!(
    run(&[
      "xrf-game",
      "import-xray-definitions",
      "out",
      "--spawn",
      "all",
      "--force",
      "--root",
      "r"
    ]),
    GameLaunchRun::ImportXrayDefinitions {
      tree: tree(Some("r")),
      directory: PathBuf::from("out"),
      spawn: Some(String::from("all")),
      is_forced: true,
    }
  );
  assert_eq!(
    plan(&["xrf-game", "help", "--json"]),
    GameLaunchPlan::Answer(GameLaunchAnswer::Help { is_json: true })
  );
  assert_eq!(
    plan(&["xrf-game", "export-shaders", "out"]),
    GameLaunchPlan::Answer(GameLaunchAnswer::ExportShaders {
      directory: Some(PathBuf::from("out")),
      tree: tree(None),
    })
  );
}

#[test]
fn runs_console_lines_from_a_file_or_standard_input_at_the_level_named() {
  assert_eq!(
    run(&[
      "xrf-game",
      "console",
      "lines.txt",
      "--root",
      "r",
      "--saves",
      "s",
      "--no-development"
    ]),
    GameLaunchRun::Console(GameConsolePlan {
      tree: tree(Some("r")),
      file: Some(PathBuf::from("lines.txt")),
      saves: Some(PathBuf::from("s")),
      is_development: false,
    })
  );

  for words in [vec!["xrf-game", "console"], vec!["xrf-game", "console", "-"]] {
    assert_eq!(
      run(&[words.as_slice(), &["--development"]].concat()),
      GameLaunchRun::Console(GameConsolePlan {
        tree: tree(None),
        file: None,
        saves: None,
        is_development: true,
      }),
      "{words:?}"
    );
  }

  assert_eq!(
    refuse_parse(&["console", "--preset", "high"]),
    ErrorKind::UnknownArgument
  );
  assert_eq!(refuse_parse(&["console", "--paused"]), ErrorKind::UnknownArgument);
}

#[test]
fn refuses_through_clap_with_the_usage_and_prints_help_and_the_version_as_no_refusal() {
  let refused: clap::Error = GameLaunchPlan::parse_from(["xrf-game", "replay", "a.jsonl", "--save-every", "0"])
    .expect_err("saves loaded back every no tick");
  let written: String = refused.to_string();

  assert!(refused.use_stderr());
  assert!(
    written.starts_with("error: 'save_every' counts ticks from 1"),
    "{written}"
  );
  assert!(written.contains("Usage: xrf-game"), "{written}");

  let beside: String = GameLaunchPlan::parse_from(["xrf-game", "verify", "a.jsonl", "--preset", "high"])
    .expect_err("a preset beside verify")
    .to_string();

  assert!(
    beside.starts_with("error: unexpected argument '--preset' found") && beside.contains("Usage: xrf-game verify"),
    "{beside}"
  );

  let unknown: clap::Error = GameLaunchPlan::parse_from(["xrf-game", "--no-such-option"]).expect_err("unknown");

  assert!(unknown.use_stderr());
  assert_eq!(unknown.kind(), ErrorKind::UnknownArgument);

  for (word, kind) in [
    ("--help", ErrorKind::DisplayHelp),
    ("--version", ErrorKind::DisplayVersion),
  ] {
    let printed: clap::Error = GameLaunchPlan::parse_from(["xrf-game", word]).expect_err("no run");

    assert_eq!(printed.kind(), kind);
    assert!(!printed.use_stderr(), "{word} prints on standard output");
  }

  assert_ne!(
    GameLaunch::USAGE_EXIT_CODE,
    GameLaunch::PARTED_EXIT_CODE,
    "a refused command line is never read as a parted replay"
  );
}

#[test]
fn opens_a_save_named_by_its_file_and_says_which_file_does_not_read() {
  let missing: String = windowed(&[
    "xrf-game",
    "load",
    "missing.xrfgs",
    "--root",
    "r",
    "--record",
    "b.jsonl",
  ])
  .read_request()
  .expect_err("no such save")
  .to_string();

  assert!(missing.contains("the save 'missing.xrfgs' cannot be read"), "{missing}");
}

#[test]
fn starts_no_game_without_the_verb_and_with_it_the_spawn_and_seed_named() {
  assert!(
    windowed(&["xrf-game", "--root", "r"])
      .read_request()
      .expect("the menu opens")
      .is_none()
  );

  let request: GameLoadRequest = windowed(&["xrf-game", "start", "all", "7", "--root", "r"])
    .read_request()
    .expect("the start reads")
    .expect("a game starts");

  assert_eq!(
    request.game,
    GameLoadSource::New(NewGameOptions {
      spawn: Some(String::from("all")),
      seed: Some(7),
      ..NewGameOptions::default()
    })
  );
  assert_eq!(request.recording, None::<GameRecordingRequest>);
}

#[test]
fn starts_a_new_game_at_the_difficulty_its_words_name_as_the_console_reads_them() {
  for (words, seed) in [
    (vec!["start", "all", "7", "veteran"], Some(7)),
    (vec!["start", "all", "veteran"], None),
    (vec!["start", "all", "VETERAN"], None),
  ] {
    let request: GameLoadRequest = windowed(&[["xrf-game"].as_slice(), &words, &["--root", "r"]].concat())
      .read_request()
      .expect("the start reads")
      .expect("a game starts");

    assert_eq!(
      request.game,
      GameLoadSource::New(NewGameOptions {
        spawn: Some(String::from("all")),
        seed,
        difficulty: Some(Difficulty::Veteran),
        ..NewGameOptions::default()
      }),
      "{words:?}"
    );
  }

  for (words, refusal) in [
    (["start", "all", "seven"], "seed is a whole number, not 'seven'"),
    (["start", "all", "hard"], "seed is a whole number, not 'hard'"),
  ] {
    assert_eq!(refuse(&words), refusal, "{words:?}");
  }

  // A word after the seed can only be a difficulty, which clap itself checks.
  assert_eq!(refuse_parse(&["start", "all", "7", "hard"]), ErrorKind::InvalidValue);
  assert_eq!(refuse_parse(&["start", "all", "veteran", "7"]), ErrorKind::InvalidValue);
}

#[test]
fn starts_a_new_game_with_all_its_options_choose_and_a_bare_start_with_nothing_chosen() {
  let game = |words: &[&str]| -> GameLoadSource {
    windowed(&[["xrf-game", "start", "--root", "r"].as_slice(), words].concat())
      .read_request()
      .expect("the start reads")
      .expect("a game starts")
      .game
  };

  assert_eq!(game(&[]), GameLoadSource::New(NewGameOptions::default()));
  assert_eq!(
    game(&[
      "--game",
      "arena",
      "--actor",
      "bandit",
      "--loadout",
      "rich",
      "--fact",
      "hired",
      "--fact",
      "level:3"
    ]),
    GameLoadSource::New(NewGameOptions {
      game: Some(String::from("arena")),
      actor: Some(EntityName::new("bandit")),
      loadout: Some(LoadoutChoice::Named(String::from("rich"))),
      facts: BTreeMap::from([
        (String::from("hired"), String::from("true")),
        (String::from("level"), String::from("3")),
      ]),
      ..NewGameOptions::default()
    })
  );
}

#[test]
fn starts_a_replay_as_the_game_its_header_names_with_its_rules() {
  let file: PathBuf = GeneratedResources::write(
    "game/arguments-replay.jsonl",
    concat!(
      r#"{"kind":"header","version":1,"spawn":"all","spawn_guid":"e08f2bd6-0991-7e8a-401f-acbc743ded58","seed":7,"#,
      r#""rules":{"difficulty":"veteran"},"actor":"bandit","loadout":{"named":"rich"},"facts":{"hired":"true"},"mode":"walk","tick_rate":100}"#
    ),
  )
  .expect("the recording is written");

  let path: String = file.display().to_string();
  let request: Option<GameLoadRequest> = windowed(&["xrf-game", "replay", &path, "--root", "r", "--save-every", "50"])
    .read_request()
    .expect("the replay's start reads");

  xrf_fs::remove_file(&file).expect("the recording is removed");

  let request: GameLoadRequest = request.expect("a game starts");

  assert_eq!(
    request.game,
    GameLoadSource::Recorded(NewGame {
      spawn: String::from("all"),
      seed: 7,
      rules: GameRules {
        difficulty: Difficulty::Veteran
      },
      actor: Some(EntityName::new("bandit")),
      loadout: Some(LoadoutChoice::Named(String::from("rich"))),
      facts: BTreeMap::from([(String::from("hired"), String::from("true"))]),
    })
  );
  assert_eq!(
    request.recording,
    Some(GameRecordingRequest::Replay {
      file,
      record: None,
      is_fast_forward: false,
      is_exit_at_end: false,
      save_every: Some(50),
    })
  );
}

#[test]
fn caches_derived_data_unless_a_run_says_no_cache() {
  assert!(windowed(&["xrf-game"]).tree.is_caching);
  assert!(!windowed(&["xrf-game", "--no-cache"]).tree.is_caching);
  assert!(matches!(
    run(&["xrf-game", "verify", "--root", "r", "--no-cache", "a.jsonl"]),
    GameLaunchRun::Verify {
      tree: GameTreeOptions { is_caching: false, .. },
      ..
    }
  ));
}

#[test]
fn plays_the_named_root_or_else_the_directory_holding_the_executable() {
  assert_eq!(tree(Some("r")).read_root().expect("the root reads"), PathBuf::from("r"));
  assert_eq!(
    tree(None).read_root().expect("the executable's directory reads"),
    std::env::current_exe()
      .expect("the test executable is known")
      .parent()
      .expect("the test executable sits in a directory")
  );
}

#[test]
fn exports_shaders_to_the_named_directory_or_else_under_the_tree() {
  let tree: GameTreeOptions = tree(Some("r"));

  assert_eq!(
    tree.read_shader_directory(Some(Path::new("out"))).expect("reads"),
    PathBuf::from("out")
  );
  assert_eq!(
    tree.read_shader_directory(None).expect("reads"),
    PathBuf::from("r").join("gamedata").join("shaders").join("xrf")
  );
}

#[test]
fn refuses_a_start_that_names_no_spawn_of_the_spawns_directory_before_any_run() {
  for spawn in ["../all", "all.spawn", "C:all", "spawns\\all"] {
    assert!(!refuse(&["start", spawn]).is_empty(), "{spawn}");
  }
}

#[test]
fn takes_a_run_as_attended_unless_a_bridge_or_a_verb_with_no_person_watching_starts_it() {
  for (words, is_attended) in [
    (vec!["xrf-game"], true),
    (vec!["xrf-game", "start", "all", "--listen"], true),
    (vec!["xrf-game", "replay", "a.jsonl"], true),
    (vec!["xrf-game", "--mcp"], false),
    (vec!["xrf-game", "start", "all", "--offscreen"], false),
    (vec!["xrf-game", "replay", "a.jsonl", "--exit-at-end"], false),
    (vec!["xrf-game", "validate-configs"], false),
    (vec!["xrf-game", "console"], false),
    (vec!["xrf-game", "verify", "a.jsonl"], false),
  ] {
    assert_eq!(run(&words).is_attended(), is_attended, "{words:?}");
  }
}

#[test]
fn watches_every_run_of_a_game_and_reports_an_error_only_of_one_in_a_window() {
  for (words, is_game, is_error_reported) in [
    (vec!["xrf-game"], true, true),
    (vec!["xrf-game", "console"], true, false),
    (vec!["xrf-game", "verify", "a.jsonl"], true, false),
    (vec!["xrf-game", "validate-configs"], false, false),
    (vec!["xrf-game", "import-xray-definitions", "out"], false, false),
  ] {
    assert_eq!(run(&words).is_game(), is_game, "{words:?}");
    assert_eq!(run(&words).is_error_reported(), is_error_reported, "{words:?}");
  }
}

#[test]
fn draws_a_hidden_window_as_the_bridge_starts_the_game_unless_it_is_told_not_to() {
  let is_drawn = |launch: &GameLaunch| -> bool {
    let words: Vec<String> = ["xrf-game".to_string()]
      .into_iter()
      .chain(launch.create_command_line())
      .collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();

    windowed(&words).window.is_drawn_hidden
  };

  for (arguments, is_drawn_hidden) in [
    (json!({ "root": "r" }), true),
    (json!({ "root": "r", "draw_hidden": true }), true),
    (json!({ "root": "r", "draw_hidden": false }), false),
  ] {
    let launch: GameLaunch = GameLaunch::of(&arguments).expect("the arguments read");

    assert_eq!(is_drawn(&launch), is_drawn_hidden, "{arguments}");
  }

  assert!(
    !windowed(&["xrf-game"]).window.is_drawn_hidden,
    "a player's run draws nothing hidden"
  );
}

#[test]
fn opens_no_window_where_asked_and_lets_none_of_its_input_play_unless_told_to() {
  let offscreen =
    |words: &[&str]| -> GameWindowOptions { windowed(&[&["xrf-game", "--offscreen"], words].concat()).window };

  assert_eq!(offscreen(&[]).display, PlatformDisplay::Offscreen);
  assert_eq!(offscreen(&[]).window_input, GameWindowInputArgument::Off);
  assert_eq!(
    offscreen(&["--window-input", "on"]).window_input,
    GameWindowInputArgument::On
  );
  assert_eq!(
    refuse_parse(&["--offscreen", "--draw-hidden"]),
    ErrorKind::ArgumentConflict,
    "an offscreen window is never hidden"
  );
}

fn read_launch(arguments: Value, is_headless: bool) -> GameLaunchRun {
  let launch: GameLaunch = GameLaunch {
    is_headless,
    ..GameLaunch::of(&arguments).expect("the arguments read")
  };
  let words: Vec<String> = ["xrf-game".to_string()]
    .into_iter()
    .chain(launch.create_command_line())
    .collect();
  let words: Vec<&str> = words.iter().map(String::as_str).collect();

  run(&words)
}

#[test]
fn reads_each_verb_line_the_bridge_writes_into_the_run_it_asks_for_with_the_bridges_endpoint() {
  let window: GameWindowOptions = GameWindowOptions {
    endpoint: Some(GameLaunchEndpoint::Streams),
    is_drawn_hidden: true,
    ..GameWindowOptions::default()
  };

  assert_eq!(
    read_launch(
      json!({
        "root": "r", "spawn": "all", "seed": 7, "difficulty": "master", "mode": "fly", "record": "-b.jsonl",
        "paused": true
      }),
      false
    ),
    GameLaunchRun::Windowed(GameWindowedPlan {
      tree: tree(Some("r")),
      start: GameWindowedStart::Start {
        options: NewGameOptions {
          spawn: Some(String::from("all")),
          seed: Some(7),
          difficulty: Some(Difficulty::Master),
          ..NewGameOptions::default()
        },
        record: Some(PathBuf::from("-b.jsonl")),
        is_paused: true,
        mode: MovementMode::Fly,
      },
      window: window.clone(),
    })
  );
  // A difficulty may follow the spawn with no seed.
  assert!(matches!(
    read_launch(json!({ "root": "r", "spawn": "all", "difficulty": "novice" }), false),
    GameLaunchRun::Windowed(GameWindowedPlan {
      start: GameWindowedStart::Start {
        options: NewGameOptions {
          seed: None,
          difficulty: Some(Difficulty::Novice),
          ..
        },
        ..
      },
      ..
    })
  ));
  assert_eq!(
    read_launch(json!({ "root": "r", "load": "-q.xrfgs", "window_input": "off" }), false),
    GameLaunchRun::Windowed(GameWindowedPlan {
      tree: tree(Some("r")),
      start: GameWindowedStart::Load {
        file: PathBuf::from("-q.xrfgs"),
        record: None,
        is_paused: false,
        mode: MovementMode::Walk,
      },
      window: GameWindowOptions {
        window_input: GameWindowInputArgument::Off,
        ..window.clone()
      },
    })
  );
  assert_eq!(
    read_launch(
      json!({ "root": "r", "replay": "--mcp", "fast_forward": true, "exit_at_end": true }),
      false
    ),
    GameLaunchRun::Windowed(GameWindowedPlan {
      tree: tree(Some("r")),
      start: GameWindowedStart::Replay {
        replay: GameReplayPlan {
          file: PathBuf::from("--mcp"),
          mode: GameReplayMode::Compare,
          is_fast_forward: true,
        },
        is_exit_at_end: true,
        is_paused: false,
      },
      window,
    })
  );
  assert_eq!(
    read_launch(json!({ "root": "r", "replay": "a.jsonl", "save_every": 100 }), true),
    GameLaunchRun::Verify {
      tree: tree(Some("r")),
      replay: GameReplayPlan {
        file: PathBuf::from("a.jsonl"),
        mode: GameReplayMode::SaveEvery(NonZeroU64::new(100).expect("not zero")),
        is_fast_forward: true,
      },
    }
  );
}

#[test]
fn runs_as_a_development_run_by_the_last_flag_named_else_by_the_build() {
  let level = |words: &[&str]| windowed(words).window.is_development;

  for verb in [
    vec![],
    vec!["start", "all"],
    vec!["load", "q.xrfgs"],
    vec!["replay", "a.jsonl"],
  ] {
    for (flags, is_development) in [
      (vec![], cfg!(debug_assertions)),
      (vec!["--development"], true),
      (vec!["--no-development"], false),
      (vec!["--development", "--no-development"], false),
      (vec!["--no-development", "--development"], true),
      (vec!["--development", "--no-development", "--development"], true),
    ] {
      assert_eq!(
        level(&[["xrf-game"].as_slice(), &verb, &flags].concat()),
        is_development,
        "{verb:?} {flags:?}"
      );
    }
  }

  // Unset, the bridge's `development` leaves the level to the build.
  for (development, is_development) in [(Some(true), true), (Some(false), false), (None, cfg!(debug_assertions))] {
    let mut arguments: Value = json!({ "root": "r", "spawn": "all" });

    if let Some(development) = development {
      arguments["development"] = json!(development);
    }

    let GameLaunchRun::Windowed(plan) = read_launch(arguments, false) else {
      panic!("a start opens a window");
    };

    assert_eq!(plan.window.is_development, is_development, "{development:?}");
  }

  assert_eq!(GameDevelopmentArguments::IS_DEVELOPMENT_UNNAMED, cfg!(debug_assertions));
  assert_eq!(
    GameWindowOptions::default().is_development,
    GameDevelopmentArguments::IS_DEVELOPMENT_UNNAMED,
    "the default options are a bare command line's"
  );
}

#[test]
fn refuses_each_development_option_without_development_with_the_usage() {
  for (words, option) in [
    (vec!["--mode", "fly"], "mode"),
    (vec!["--mode", "walk"], "mode"),
    (vec!["start", "all", "--paused"], "paused"),
    (vec!["start", "all", "--mode", "fly"], "mode"),
    (vec!["load", "q.xrfgs", "--paused"], "paused"),
    (vec!["load", "q.xrfgs", "--mode", "fly"], "mode"),
    (vec!["replay", "a.jsonl", "--paused"], "paused"),
  ] {
    assert_eq!(
      refuse(&[words.as_slice(), &["--no-development"]].concat()),
      format!("'--{option}' is a development option; this run starts without --development"),
      "{words:?}"
    );
    assert!(
      windowed(&[["xrf-game"].as_slice(), &words, &["--no-development", "--development"]].concat())
        .window
        .is_development,
      "{words:?} taken in a development run"
    );
  }

  let refused: clap::Error = GameLaunchPlan::parse_from(["xrf-game", "start", "all", "--paused", "--no-development"])
    .expect_err("a development option without development");
  let written: String = refused.to_string();

  assert!(refused.use_stderr());
  assert_eq!(refused.kind(), ErrorKind::ArgumentConflict);
  assert!(
    written.starts_with("error: '--paused' is a development option") && written.contains("Usage: xrf-game"),
    "{written}"
  );
  assert!(
    !windowed(&["xrf-game", "start", "all", "--no-development"])
      .window
      .is_development,
    "a release run starts a game"
  );
}

#[test]
fn plays_window_input_on_unless_named_off() {
  let window_input = |words: &[&str]| windowed(words).window.window_input;

  assert_eq!(window_input(&["xrf-game"]), GameWindowInputArgument::On);
  assert_eq!(
    window_input(&["xrf-game", "--window-input", "on"]),
    GameWindowInputArgument::On
  );
  assert_eq!(
    window_input(&["xrf-game", "--window-input", "off"]),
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
