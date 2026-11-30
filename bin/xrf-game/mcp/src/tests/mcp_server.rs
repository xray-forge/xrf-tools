use std::path::PathBuf;

use serde_json::Value;

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_logs::GameLogs;
use crate::server::mcp_server::McpServer;

fn server() -> McpServer {
  McpServer::new(GameBridge::new(
    PathBuf::from("no-such-game.exe"),
    GameLogs::new(Vec::new()),
    Vec::new(),
  ))
}

fn answer(server: &mut McpServer, line: &str) -> Value {
  server.handle_line(line).expect("a request is answered")
}

#[test]
fn introduces_itself_in_the_version_asked_else_its_latest() {
  let mut server: McpServer = server();
  let asked: Value = answer(
    &mut server,
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
  );
  let unknown: Value = answer(
    &mut server,
    r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#,
  );

  assert_eq!(asked["result"]["protocolVersion"], "2025-06-18");
  assert_eq!(asked["result"]["serverInfo"]["name"], McpServer::NAME);
  assert_eq!(asked["id"], 1);
  assert_eq!(unknown["result"]["protocolVersion"], McpServer::PROTOCOL_VERSIONS[0]);
}

#[test]
fn lists_its_tools_game_read_and_game_errors_among_them_and_answers_a_notification_with_nothing() {
  let mut server: McpServer = server();
  let listed: Value = answer(&mut server, r#"{"jsonrpc":"2.0","id":"a","method":"tools/list"}"#);
  let names: Vec<&str> = listed["result"]["tools"]
    .as_array()
    .expect("a list")
    .iter()
    .filter_map(|tool| tool["name"].as_str())
    .collect();

  assert_eq!(
    names,
    [
      "game_start",
      "game_attach",
      "game_detach",
      "game_read",
      "game_pose",
      "game_input",
      "game_console",
      "game_wait",
      "game_capture",
      "game_log",
      "game_errors",
      "game_quit"
    ]
  );
  assert!(
    server
      .handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
      .is_none()
  );
}

#[test]
fn fails_a_call_as_a_tool_result_and_an_unknown_method_or_tool_as_an_error() {
  let mut server: McpServer = server();
  let status: Value = answer(
    &mut server,
    r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"game_read","arguments":{"what":"status"}}}"#,
  );
  let unknown: Value = answer(
    &mut server,
    r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"game_read","arguments":{"what":"dreams"}}}"#,
  );
  let pose: Value = answer(
    &mut server,
    r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"game_pose","arguments":{"position":[1,2]}}}"#,
  );

  assert_eq!(status["result"]["isError"], true);
  assert!(
    status["result"]["content"][0]["text"]
      .as_str()
      .is_some_and(|text| text.contains("no game runs"))
  );
  assert_eq!(unknown["result"]["isError"], true);
  assert!(
    unknown["result"]["content"][0]["text"]
      .as_str()
      .is_some_and(|text| text.contains("do not read as a subject")),
    "refused before a game is asked"
  );
  assert_eq!(pose["result"]["isError"], true);

  let camera: Value = answer(
    &mut server,
    concat!(
      r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"game_pose","#,
      r#""arguments":{"position":[1,2,3],"target":[1,2,4],"camera":"eyes"}}}"#
    ),
  );

  assert!(
    camera["result"]["content"][0]["text"]
      .as_str()
      .is_some_and(|text| text.contains("'camera' must be \"actor\" or \"free\"")),
    "refused before a game is asked: {camera}"
  );

  // Past `f32`'s range a coordinate would turn infinite and reach the game as null, a line it cannot read.
  let huge: Value = answer(
    &mut server,
    concat!(
      r#"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"game_pose","#,
      r#""arguments":{"position":[1e39,0,0],"target":[1,2,4],"camera":"free"}}}"#
    ),
  );

  assert!(
    huge["result"]["content"][0]["text"]
      .as_str()
      .is_some_and(|text| text.contains("'position' must be three finite numbers")),
    "refused before a game is asked: {huge}"
  );

  // A count past `f32`'s range would turn infinite and reach the game as null; one past the bound turns no look.
  for (arguments, refusal) in [
    (
      r#"{"inputs":[{"type":"turn","dx":1e39}]}"#,
      "a mouse count of inf is past",
    ),
    (
      r#"{"inputs":[{"type":"move","dy":-200000}]}"#,
      "a mouse count of -200000 is past",
    ),
  ] {
    let refused: Value = answer(
      &mut server,
      &format!(
        r#"{{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{{"name":"game_input","arguments":{arguments}}}}}"#
      ),
    );

    assert!(
      refused["result"]["content"][0]["text"]
        .as_str()
        .is_some_and(|text| text.contains(refusal)),
      "refused before a game is asked: {refused}"
    );
  }

  // A turn in bounds reaches the bridge, which has no game to ask.
  let turned: Value = answer(
    &mut server,
    concat!(
      r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"game_input","#,
      r#""arguments":{"inputs":[{"type":"turn","dx":628,"ms":1000}]}}}"#
    ),
  );

  assert!(
    turned["result"]["content"][0]["text"]
      .as_str()
      .is_some_and(|text| text.contains("no game runs")),
    "{turned}"
  );
  assert_eq!(
    answer(
      &mut server,
      r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"game_dance"}}"#
    )["error"]["code"],
    -32_602
  );
  assert_eq!(
    answer(&mut server, r#"{"jsonrpc":"2.0","id":6,"method":"resources/list"}"#)["error"]["code"],
    -32_601
  );
  assert_eq!(answer(&mut server, "{oops")["error"]["code"], -32_700);
}

/// The text of a `game_wait` called with `arguments`, which must fail.
fn refuse_wait(server: &mut McpServer, arguments: &str) -> String {
  let line: String = format!(
    r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"game_wait","arguments":{arguments}}}}}"#
  );
  let answered: Value = answer(server, &line);

  assert_eq!(answered["result"]["isError"], true, "{arguments}");

  answered["result"]["content"][0]["text"]
    .as_str()
    .unwrap_or_default()
    .to_owned()
}

#[test]
fn refuses_a_wait_naming_no_goal_or_two_or_out_of_bounds_before_a_game_is_asked() {
  let mut server: McpServer = server();
  let long: String = "x".repeat(201);

  for (arguments, refusal) in [
    (
      "{}",
      "name exactly one of 'tick', 'ticks', 'game_seconds' or 'log' to wait for, not 0",
    ),
    (r#"{"tick":5,"log":"paused"}"#, "not 2"),
    (r#"{"tick":-1}"#, "'tick' must be a whole number at or above 0"),
    (r#"{"ticks":1.5}"#, "'ticks' must be a whole number at or above 0"),
    (r#"{"game_seconds":-3}"#, "-3 is no span of game seconds"),
    (r#"{"log":""}"#, "a log wait needs a text to look for"),
    (&format!(r#"{{"log":"{long}"}}"#), "201 characters long, past the 200"),
    (
      r#"{"ticks":10,"timeout_ms":120001}"#,
      "longer than the 120000 ms one may last",
    ),
    (
      r#"{"ticks":10,"timeout_ms":18446744073709551615}"#,
      "longer than the 120000 ms one may last",
    ),
    (
      r#"{"ticks":10,"timeout_ms":1e30}"#,
      "'timeout_ms' must be a whole number",
    ),
  ] {
    let text: String = refuse_wait(&mut server, arguments);

    assert!(text.contains(refusal), "{arguments}: {text}");
  }

  // A goal in bounds reaches the bridge, which has no game to ask.
  assert!(refuse_wait(&mut server, r#"{"ticks":10,"timeout_ms":120000}"#).contains("no game runs"));
}
