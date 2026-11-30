use clap::Parser;
use xrf_game_mcp::{GameLaunch, GameLaunchMode};

use crate::arguments::game_arguments::GameArguments;

/// The command line `words` reads as.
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
      level: None,
      ..GameLaunch::new("r", "l")
    };

    change(&mut launch);
    launch.check()
  };

  assert_eq!(
    replay(&["--level", "zaton"]).check_replay(),
    launch(|launch| launch.level = Some(String::from("zaton")))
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
    replay(&["--record", "b.jsonl"]).check_replay(),
    launch(|launch| launch.record = Some(String::from("b.jsonl")))
  );
  assert!(replay(&["--level", "zaton"]).check_replay().is_some());
  assert!(
    replay(&["--level", "zaton"])
      .read_request()
      .is_err_and(|error| error.to_string().contains("'level' cannot go with 'replay'")),
    "refused before the recording is read"
  );
  assert_eq!(replay(&["--paused", "--window-input", "off"]).check_replay(), None);
  assert_eq!(
    parse(&["xrf-game", "--root", "r", "--level", "l", "--mode", "fly"]).check_replay(),
    None
  );
}
