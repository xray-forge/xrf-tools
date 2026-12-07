use std::path::PathBuf;

use clap::Parser;
use xrf_game_wire::{GameLaunch, GameLaunchMode};

use crate::arguments::game_arguments::GameArguments;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;

/// Parses the command line `words`.
fn parse(words: &[&str]) -> GameArguments {
  GameArguments::try_parse_from(words).expect("the command line reads")
}

#[test]
fn refuses_a_replay_beside_what_it_takes_from_its_recording_as_the_bridge_does_in_its_words() {
  let replay = |extra: &[&str]| -> GameArguments {
    parse(&[["xrf-game", "--root", "r", "--replay", "a.jsonl"].as_slice(), extra].concat())
  };
  let launch = |change: fn(&mut GameLaunch)| -> Option<String> {
    let mut launch: GameLaunch = GameLaunch {
      replay: Some(String::from("a.jsonl")),
      spawn: None,
      ..GameLaunch::new("r", "l")
    };

    change(&mut launch);
    launch.check()
  };

  assert_eq!(
    replay(&["--start", "all"]).check_replay(),
    launch(|launch| launch.spawn = Some(String::from("all")))
  );
  assert_eq!(
    replay(&["--mode", "walk"]).check_replay(),
    launch(|launch| launch.mode = Some(GameLaunchMode::Walk))
  );
  assert_eq!(
    replay(&["--seed", "7"]).check_replay(),
    launch(|launch| launch.seed = Some(7))
  );
  assert_eq!(
    replay(&["--record", "a.jsonl"]).check_replay(),
    launch(|launch| launch.record = Some(String::from("a.jsonl")))
  );
  assert!(replay(&["--record", "a.jsonl"]).check_replay().is_some());
  assert_eq!(replay(&["--record", "b.jsonl"]).check_replay(), None);
  assert_eq!(launch(|launch| launch.record = Some(String::from("b.jsonl"))), None);
  assert!(replay(&["--start", "all"]).check_replay().is_some());
  assert!(
    replay(&["--start", "all"])
      .read_start()
      .is_err_and(|error| error.to_string().contains("'spawn' cannot go with 'replay'")),
    "refused before the recording is read"
  );
  assert_eq!(replay(&["--paused", "--window-input", "off"]).check_replay(), None);
  assert_eq!(replay(&["--fast-forward"]).check_replay(), None);
  assert_eq!(
    parse(&["xrf-game", "--root", "r", "--fast-forward"]).check_replay(),
    Some(String::from("'fast_forward' is of a replay: name its 'replay' too"))
  );
  assert_eq!(
    parse(&["xrf-game", "--root", "r", "--start", "l", "--mode", "fly"]).check_replay(),
    None
  );
}

#[test]
fn refuses_an_option_of_the_game_started_at_once_with_none_started_as_the_bridge_does_in_its_words() {
  let opened = |extra: &[&str]| -> GameArguments { parse(&[["xrf-game", "--root", "r"].as_slice(), extra].concat()) };
  let launch = |change: fn(&mut GameLaunch)| -> Option<String> {
    let mut launch: GameLaunch = GameLaunch {
      spawn: None,
      ..GameLaunch::new("r", "l")
    };

    change(&mut launch);
    launch.check()
  };

  assert_eq!(
    opened(&["--seed", "7"]).check_start(),
    launch(|launch| launch.seed = Some(7))
  );
  assert_eq!(
    opened(&["--record", "b.jsonl"]).check_start(),
    launch(|launch| launch.record = Some(String::from("b.jsonl")))
  );
  assert_eq!(
    opened(&["--paused"]).check_start(),
    launch(|launch| launch.is_paused = true)
  );
  assert!(opened(&["--seed", "7"]).check_start().is_some());
  assert_eq!(
    opened(&["--start", "all", "--seed", "7", "--paused"]).check_start(),
    None
  );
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
  assert_eq!(request.game, GameLoadSource::New { seed: 7 });
}

#[test]
fn plays_the_named_root_or_else_the_folder_holding_the_executable() {
  assert_eq!(
    parse(&["xrf-game", "--root", "r"]).read_tree().expect("the root reads"),
    PathBuf::from("r")
  );
  assert_eq!(
    parse(&["xrf-game"]).read_tree().expect("the executable's folder reads"),
    std::env::current_exe()
      .expect("the test executable is known")
      .parent()
      .expect("the test executable sits in a folder")
  );
}

#[test]
fn exports_shaders_to_the_named_folder_or_else_under_the_tree() {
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
fn refuses_a_start_that_names_no_spawn_of_the_spawns_folder() {
  for spawn in ["../all", "all.spawn", "C:all", "spawns\\all"] {
    assert!(
      parse(&["xrf-game", "--root", "r", "--start", spawn])
        .read_start()
        .is_err(),
      "{spawn}"
    );
  }
}
