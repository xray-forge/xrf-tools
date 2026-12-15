use std::io::Cursor;

use crate::bridge::game_stderr_tail::GameStderrTail;

/// Drains `written` as a game's standard error and returns the tail kept.
fn drain(written: Vec<u8>) -> String {
  GameStderrTail::drain(Cursor::new(written), "xrf-game-mcp-test-errors")
    .expect("the thread starts")
    .wait_tail()
    .expect("the stream ended")
}

#[test]
fn keeps_what_the_game_wrote_with_its_ends_trimmed() {
  assert_eq!(
    drain(b"error: 'seed' is of the game started at once\n\nUsage: xrf-game [OPTIONS]\n".to_vec()),
    "error: 'seed' is of the game started at once\n\nUsage: xrf-game [OPTIONS]"
  );
  assert_eq!(drain(Vec::new()), "");
}

#[test]
fn keeps_only_the_last_bytes_of_a_long_stream_from_a_whole_line() {
  let mut written: Vec<u8> = Vec::new();

  for line in 0..10_000 {
    written.extend_from_slice(format!("line {line}\n").as_bytes());
  }

  written.extend_from_slice(b"error: the last word");

  let tail: String = drain(written);

  assert!(tail.len() <= GameStderrTail::MOST_BYTES, "{}", tail.len());
  assert!(tail.starts_with("line "), "a cut line is left out: {tail}");
  assert!(tail.ends_with("line 9999\nerror: the last word"), "{tail}");
}

#[test]
fn answers_the_tail_once() {
  let tail: GameStderrTail =
    GameStderrTail::drain(Cursor::new(b"said".to_vec()), "xrf-game-mcp-test-errors").expect("the thread starts");

  assert_eq!(tail.wait_tail().as_deref(), Some("said"));
  assert_eq!(tail.wait_tail(), None, "asked for already");
}
