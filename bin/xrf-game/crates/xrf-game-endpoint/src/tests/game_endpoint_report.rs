use std::time::Instant;

use log::Level;
use serde_json::json;
use xrf_game_wire::{GameRequestKind, GameResponse, GameWaitRequest, GameWaitUntil};

use crate::game_endpoint_report::GameEndpointReport;

fn console(line: &str) -> GameRequestKind {
  GameRequestKind::Console { line: line.to_owned() }
}

fn wait(console: Option<&str>) -> GameRequestKind {
  GameRequestKind::Wait(GameWaitRequest {
    until: GameWaitUntil::Ticks { ticks: 10 },
    timeout_ms: None,
    console: console.map(str::to_owned),
  })
}

#[test]
fn logs_what_changes_the_game_at_info_and_reads_and_plain_waits_at_debug() {
  assert_eq!(GameEndpointReport::get_level(&console("pause on")), Level::Info);
  assert_eq!(GameEndpointReport::get_level(&GameRequestKind::Quit), Level::Info);
  assert_eq!(GameEndpointReport::get_level(&wait(Some("step 10"))), Level::Info);
  assert_eq!(GameEndpointReport::get_level(&wait(None)), Level::Debug);
  assert_eq!(
    GameEndpointReport::get_level(&GameRequestKind::Read {
      name: String::from("status"),
      values: json!({}),
    }),
    Level::Debug
  );
}

#[test]
fn describes_a_request_as_its_line_cut_past_three_hundred_characters() {
  assert_eq!(
    GameEndpointReport::describe(&console("pause on")),
    r#"{"kind":"console","line":"pause on"}"#
  );

  let long: String = GameEndpointReport::describe(&console(&"a".repeat(1_000)));

  assert_eq!(long.chars().count(), 304);
  assert!(long.ends_with(" ..."));
}

#[test]
fn forgets_a_request_once_answered_and_every_one_when_the_bridge_leaves() {
  let mut report: GameEndpointReport = GameEndpointReport::default();
  let now: Instant = Instant::now();

  report.take("1", &console("pause on"), now);
  report.take("2", &wait(None), now);
  report.take("3", &GameRequestKind::Quit, now);
  report.answer(&GameResponse::succeed("1", json!({ "lines": [] })), now);
  report.answer(&GameResponse::fail("2", "the wait timed out"), now);

  assert_eq!(report.count_taken(), 1);

  // An answer to a request that no longer waits, as after a leave, changes nothing.
  report.leave();
  report.answer(&GameResponse::fail("3", "the game ended before it answered"), now);

  assert_eq!(report.count_taken(), 0);
}
