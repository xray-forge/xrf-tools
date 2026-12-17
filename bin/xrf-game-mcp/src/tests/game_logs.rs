use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use log::Level;
use serde_json::{Value, json};
use xrf_logging::LogRun;

use crate::bridge::log::game_bridge_log_setup::GameBridgeLogSetup;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::bridge::log::game_logs::GameLogs;
use crate::tests::fixtures::{create_directory, create_line};

fn query(arguments: Value) -> GameLogQuery {
  GameLogQuery::of(&arguments).expect("the arguments read")
}

/// Returns the mark in an answer.
fn find_mark(answer: &str) -> GameLogMark {
  let text: &str = answer
    .lines()
    .find_map(|line| line.strip_prefix("Mark: "))
    .expect("a mark");

  GameLogMark::parse(text).expect("a mark reads")
}

/// Writes a log of four records, the second a three-line error.
fn write_log(logs: &Path, name: &str) -> PathBuf {
  let path: PathBuf = logs.join(name);
  let text: String = [
    create_line(1, Level::Info, "xrf_game::run", "the game starts"),
    create_line(
      2,
      Level::Error,
      "xrf_world::weather",
      "no cycle\nreason: missing\nkept the last",
    ),
    create_line(3, Level::Debug, "xrf_game::console", "ran status"),
    create_line(4, Level::Warn, "xrf_audio", "a voice is dropped"),
  ]
  .concat();

  xrf_fs::write(&path, text).expect("written");

  path
}

/// Backdates `path` by a minute, so another file is newest.
fn age(path: &Path) {
  xrf_fs::File::options()
    .write(true)
    .open(path)
    .and_then(|file| file.set_modified(SystemTime::now() - Duration::from_secs(60)))
    .expect("dated");
}

#[test]
fn reads_the_newest_game_log_and_no_other_log_while_no_game_is_driven_and_says_so() {
  let logs: PathBuf = create_directory("newest");
  let older: PathBuf = logs.join("xrf-game.2026-11-27T01-00-00Z.1.log");
  let newer: PathBuf = write_log(&logs, "xrf-game.2026-11-27T02-00-00Z.2.log");

  xrf_fs::write(&older, create_line(0, Level::Info, "old", "old")).expect("written");
  xrf_fs::write(logs.join("xrf-editor.2026-11-27T03-00-00Z.3.log"), "the app's\n").expect("written");
  age(&older);

  let answer: String = GameLogs::new(vec![logs.clone()])
    .read(&query(json!({ "lines": 2 })), None)
    .expect("a log reads");

  assert!(
    answer.starts_with(&format!(
      "Log: {} (the newest; no game is driven)\nMark: ",
      newer.display()
    )),
    "{answer}"
  );
  assert!(answer.contains("2 earlier records left out"), "{answer}");
  assert!(answer.ends_with("] ran status\n[2026-11-29T00:00:04.000Z WARN  xrf_audio] a voice is dropped"));

  let _ = xrf_fs::remove_dir_all(&logs);
}

/// The bridge writes its own log beside the game's, named as its logger names it, and with the bridge's process
/// number: no read takes it for the game's, though it is newer and holds an error.
#[test]
fn never_takes_the_bridges_own_newer_log_for_the_games() {
  let logs: PathBuf = create_directory("bridge");
  let game: PathBuf = write_log(
    &logs,
    &format!("xrf-game.2026-11-27T01-00-00Z.{}.log", std::process::id()),
  );
  let bridge: LogRun = LogRun::open(GameBridgeLogSetup::LOG_NAME, std::slice::from_ref(&logs)).expect("opened");
  let mut file: &xrf_fs::File = &bridge.log.file;

  file
    .write_all(create_line(5, Level::Error, "xrf_game_mcp", "the bridge's error").as_bytes())
    .expect("written");
  age(&game);

  let reads: GameLogs = GameLogs::new(vec![logs.clone()]);

  for driven in [None, Some(std::process::id())] {
    let answer: String = reads.read(&query(json!({})), driven).expect("read");
    let errors: String = reads.read_errors(None, driven).expect("read");

    assert!(answer.starts_with(&format!("Log: {}", game.display())), "{answer}");
    assert!(
      !answer.contains("the bridge's") && !errors.contains("the bridge's"),
      "{errors}"
    );
  }

  assert!(
    !reads.describe_end(std::process::id()).contains("the bridge's"),
    "a departed game's end is its own log's"
  );

  drop(bridge);
  let _ = xrf_fs::remove_dir_all(&logs);
}

#[test]
fn reads_the_driven_games_own_log_while_another_game_writes_a_newer_one() {
  let logs: PathBuf = create_directory("driven");
  let driven: PathBuf = write_log(&logs, "xrf-game.2026-11-27T01-00-00Z.41.log");

  xrf_fs::write(
    logs.join("xrf-game.2026-11-27T02-00-00Z.42.log"),
    create_line(0, Level::Error, "xrf_game", "another game's error"),
  )
  .expect("written");
  age(&driven);

  let reads: GameLogs = GameLogs::new(vec![logs.clone()]);
  let answer: String = reads.read(&query(json!({})), Some(41)).expect("read");
  let errors: String = reads.read_errors(None, Some(41)).expect("read");

  assert!(
    answer.starts_with(&format!(
      "Log: {} (the driven game's, process 41)\nMark: ",
      driven.display()
    )),
    "{answer}"
  );
  assert!(!answer.contains("another game's"), "{answer}");
  assert!(
    errors.contains("no cycle") && !errors.contains("another game's"),
    "{errors}"
  );
  assert!(
    reads
      .read(&query(json!({})), Some(43))
      .expect_err("no log of its own")
      .to_string()
      .contains("the driven game (process 43) has written no log yet")
  );

  let _ = xrf_fs::remove_dir_all(&logs);
}

#[test]
fn keeps_or_drops_a_record_whole_by_its_level_and_by_text_in_any_of_its_lines() {
  let logs: PathBuf = create_directory("filters");

  write_log(&logs, "xrf-game.2026-11-27T02-00-00Z.2.log");

  let reads: GameLogs = GameLogs::new(vec![logs.clone()]);
  let warnings: String = reads.read(&query(json!({ "level": "warn" })), None).expect("read");
  let matched: String = reads.read(&query(json!({ "match": "MISSING" })), None).expect("read");

  assert!(warnings.contains("no cycle\n    reason: missing\n    kept the last\n[") && warnings.contains("a voice"));
  assert!(!warnings.contains("ran status") && !warnings.contains("the game starts"));
  assert!(
    matched.ends_with("] no cycle\n    reason: missing\n    kept the last"),
    "a further line's text keeps the whole record: {matched}"
  );
  assert!(
    reads
      .read(&query(json!({ "match": "nothing logs this" })), None)
      .expect("read")
      .ends_with("No record matches")
  );

  let _ = xrf_fs::remove_dir_all(&logs);
}

#[test]
fn answers_only_the_records_after_a_mark_and_says_when_the_driven_log_is_another_file() {
  let logs: PathBuf = create_directory("mark");
  let path: PathBuf = write_log(&logs, "xrf-game.2026-11-27T02-00-00Z.2.log");
  let reads: GameLogs = GameLogs::new(vec![logs.clone()]);
  let mark: GameLogMark = find_mark(&reads.read(&query(json!({})), None).expect("read"));

  xrf_fs::write(
    &path,
    [
      xrf_fs::read_to_string(&path).expect("read"),
      create_line(9, Level::Info, "xrf_game", "later"),
    ]
    .concat(),
  )
  .expect("appended");

  let after: String = reads
    .read(&query(json!({ "after": mark.to_string() })), None)
    .expect("read");

  assert!(
    after.ends_with("\n[2026-11-29T00:00:09.000Z INFO  xrf_game] later"),
    "{after}"
  );
  assert_eq!(
    after.lines().count(),
    3,
    "the path, the mark and the one later record: {after}"
  );
  assert!(find_mark(&after).offset > mark.offset);

  let errors: String = reads.read_errors(Some(&find_mark(&after)), None).expect("read");

  assert!(errors.ends_with("No error or warning"), "{errors}");

  // A new game writes a new log, newer than the mark's: with none driven the mark's own log is read on.
  let new_game: PathBuf = write_log(&logs, "xrf-game.2026-11-27T05-00-00Z.7.log");

  age(&path);

  let named: String = reads
    .read(&query(json!({ "after": mark.to_string() })), None)
    .expect("read");

  assert!(
    named.starts_with(&format!(
      "Log: {} (the one the mark names; no game is driven)",
      path.display()
    )),
    "{named}"
  );

  // Driving the new game, the mark names another file than its log.
  let other: String = reads
    .read(&query(json!({ "after": mark.to_string() })), Some(7))
    .expect("read");

  assert!(other.starts_with(&format!("Log: {}", new_game.display())), "{other}");
  assert!(other.contains("The log is another file now, a new game's"), "{other}");
  assert!(other.contains("the game starts"), "read from its top: {other}");

  let _ = xrf_fs::remove_dir_all(&logs);
}

#[test]
fn refuses_a_count_of_lines_out_of_bounds_a_long_match_or_a_mark_it_never_gave() {
  assert_eq!(
    query(json!({ "lines": GameLogQuery::MOST_LINES })).lines,
    GameLogQuery::MOST_LINES
  );

  for arguments in [
    json!({ "lines": u64::MAX }),
    json!({ "lines": GameLogQuery::MOST_LINES + 1 }),
    json!({ "lines": 0 }),
    json!({ "lines": "many" }),
    json!({ "match": "x".repeat(GameLogQuery::LONGEST_MATCH + 1) }),
    json!({ "level": "off" }),
  ] {
    assert!(GameLogQuery::of(&arguments).is_err(), "{arguments}");
  }

  assert_eq!(
    GameLogQuery::of(&json!({ "lines": 2001 })).err().as_deref(),
    Some("'lines' must be a whole number from 1 to 2000")
  );

  for mark in [
    "no mark",
    "xrf-game.a.log@-1",
    "..\\secrets\\xrf-game.a.log@0",
    "xrf-editor.a.log@0",
    &format!("xrf-game.{}.log@0", "a".repeat(GameLogMark::LONGEST)),
  ] {
    assert!(GameLogQuery::of(&json!({ "after": mark })).is_err(), "{mark}");
  }
}

#[test]
fn says_when_the_game_wrote_no_log() {
  let logs: PathBuf = create_directory("none");

  assert!(GameLogs::new(vec![logs.clone()]).read(&query(json!({})), None).is_err());

  let _ = xrf_fs::remove_dir_all(&logs);
}
