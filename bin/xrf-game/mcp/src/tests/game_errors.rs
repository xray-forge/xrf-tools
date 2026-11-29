use std::fs;
use std::path::PathBuf;

use log::{Level, Record};
use xrf_logging::{LogLayout, LogPanic, LogTimestamp};

use crate::bridge::game_errors::GameErrors;
use crate::bridge::game_logs::GameLogs;

fn directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-errors-{name}-{}", std::process::id()));

  let _ = fs::remove_dir_all(&directory);
  fs::create_dir_all(&directory).expect("the directory is made");

  directory
}

fn line(second: u64, level: Level, target: &str, text: &str) -> String {
  LogLayout::format_line(
    &Record::builder()
      .level(level)
      .target(target)
      .args(format_args!("{text}"))
      .build(),
    &LogTimestamp::of_unix_millis(1_795_910_400_000 + second * 1_000),
  )
}

#[test]
fn groups_warnings_and_errors_by_message_with_counts_errors_first_and_a_panic_whole_before_all() {
  let logs: PathBuf = directory("groups");
  let panic: String = format!(
    "{}'xrf-game-loop' at src\\step.rs:3:9: the reason\nBacktrace (9 frames of the panic's handling and 4 of the \
     thread's start left out):\n   9: xrf_game::step\n             at src\\step.rs:3",
    LogPanic::PREFIX
  );

  fs::write(
    logs.join("xrf-game.2026-11-27T02-00-00Z.2.log"),
    [
      line(1, Level::Warn, "xrf_audio", "a voice is dropped"),
      line(2, Level::Info, "xrf_game", "fine"),
      line(3, Level::Warn, "xrf_audio", "a voice is dropped"),
      line(4, Level::Error, "xrf_world", "no cycle"),
      line(5, Level::Warn, "xrf_audio", "a voice is dropped"),
      line(6, Level::Error, "xrf_logging::log_setup", &panic),
    ]
    .concat(),
  )
  .expect("written");

  let answer: String = GameLogs::new(vec![logs.clone()]).read_errors(None).expect("read");
  let body: Vec<&str> = answer.lines().skip(2).collect();

  assert_eq!(body[0], "2 errors and 3 warnings: 1 panics, 2 groups");
  assert_eq!(body[1], "Panic:");
  assert!(body[2].ends_with(&format!(
    "] {}'xrf-game-loop' at src\\step.rs:3:9: the reason",
    LogPanic::PREFIX
  )));
  assert_eq!(
    body[4], "       9: xrf_game::step",
    "the backtrace whole, as the log holds it"
  );
  assert_eq!(body[6], "ERROR xrf_world, once at 2026-11-29T00:00:04.000Z:");
  assert_eq!(body[7], "    no cycle");
  assert_eq!(
    body[8],
    "WARN xrf_audio, 3 times from 2026-11-29T00:00:01.000Z to 2026-11-29T00:00:05.000Z:"
  );

  let _ = fs::remove_dir_all(&logs);
}

#[test]
fn shows_a_bounded_number_of_groups_and_says_how_many_were_left_out() {
  let logs: PathBuf = directory("bounded");
  let text: String = (0..GameErrors::MOST_SHOWN + 5)
    .map(|index| line(1, Level::Warn, "xrf_world", &format!("object {index} has no visual")))
    .collect();

  fs::write(logs.join("xrf-game.2026-11-27T02-00-00Z.2.log"), text).expect("written");

  let answer: String = GameLogs::new(vec![logs.clone()]).read_errors(None).expect("read");

  assert!(answer.ends_with("5 more groups left out, 5 records"), "{answer}");
  assert_eq!(answer.matches("WARN xrf_world, once").count(), GameErrors::MOST_SHOWN);

  let _ = fs::remove_dir_all(&logs);
}
