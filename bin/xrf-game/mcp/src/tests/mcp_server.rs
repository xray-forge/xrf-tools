use std::path::PathBuf;

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::game_launch_mode::GameLaunchMode;
use crate::bridge::game_launch_window_input::GameLaunchWindowInput;
use crate::bridge::log::game_logs::GameLogs;
use crate::server::mcp_server::McpServer;
use crate::server::mcp_tools::McpTools;
use crate::wire::game_capture_mode::GameCaptureMode;
use crate::wire::game_frame_section::GameFrameSection;
use crate::wire::game_input::GameInput;
use crate::wire::game_pose_camera::GamePoseCamera;
use crate::wire::game_read_subject::GameReadSubject;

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

/// The text of the tool `name` called with `arguments`, and whether it failed.
fn call(server: &mut McpServer, name: &str, arguments: &str) -> (String, bool) {
  let line: String =
    format!(r#"{{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{{"name":"{name}","arguments":{arguments}}}}}"#);
  let answered: Value = answer(server, &line);

  (
    answered["result"]["content"][0]["text"]
      .as_str()
      .unwrap_or_default()
      .to_owned(),
    answered["result"]["isError"] == true,
  )
}

/// The text of the tool `name` called with `arguments`, which must fail.
fn refuse(server: &mut McpServer, name: &str, arguments: &str) -> String {
  let (text, is_error) = call(server, name, arguments);

  assert!(is_error, "{name} {arguments}: {text}");

  text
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

  assert!(refuse(&mut server, "game_read", r#"{"what":"status"}"#).contains("no game runs"));
  assert!(refuse(&mut server, "game_read", r#"{"what":"dreams"}"#).contains("unknown variant `dreams`"));
  assert!(refuse(&mut server, "game_pose", r#"{"position":[1,2]}"#).contains("the arguments do not read"));
  assert!(refuse(&mut server, "game_capture", r#"{"mode":"jpeg"}"#).contains("unknown variant `jpeg`"));
  assert!(refuse(&mut server, "game_capture", r#"{"mode":"clean"}"#).contains("no game runs"));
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

#[test]
fn refuses_a_pose_that_is_not_three_finite_numbers_each_before_a_game_is_asked() {
  let mut server: McpServer = server();
  let bound: String = String::from(
    "The bridge refused: a pose's position and target must be finite numbers of at most 100000 m either way",
  );

  for (arguments, refusal) in [
    // Past `f32`'s range a coordinate turns infinite and would reach the game as null, a line it cannot read.
    (
      r#"{"position":[1e39,0,0],"target":[1,2,4],"camera":"free"}"#,
      bound.as_str(),
    ),
    (r#"{"position":[100001,0,0],"target":[1,2,4]}"#, bound.as_str()),
    (
      r#"{"position":[1,"a",2],"target":[1,2,4]}"#,
      "invalid type: string \"a\"",
    ),
    (
      r#"{"position":[1e39,5,6,7],"target":[1,2,4]}"#,
      "the arguments do not read",
    ),
    (
      r#"{"position":[1,2,3],"target":[1,2,4],"camera":"eyes"}"#,
      "unknown variant `eyes`",
    ),
  ] {
    let text: String = refuse(&mut server, "game_pose", arguments);

    assert!(text.starts_with(GameFailure::BRIDGE), "{arguments}: {text}");
    assert!(text.contains(refusal), "{arguments}: {text}");
  }

  assert!(refuse(&mut server, "game_pose", r#"{"position":[1,2,3],"target":[1,2,4]}"#).contains("no game runs"));
}

#[test]
fn refuses_a_read_count_or_span_past_its_bound_and_never_holds_one() {
  let mut server: McpServer = server();

  for (arguments, refusal) in [
    (
      r#"{"what":"alife","rows":201}"#,
      "'rows' 201 is past the 200 a read lists",
    ),
    (
      r#"{"what":"sound","voices":201}"#,
      "'voices' 201 is past the 200 a read lists",
    ),
    (
      r#"{"what":"frame","seconds":1e39}"#,
      "inf is no span: give seconds above 0 and at most 10",
    ),
    (
      r#"{"what":"object","object_id":9007199254740992}"#,
      "9007199254740992 is no object id",
    ),
    (r#"{"what":"frame","seconds":0}"#, "0 is no span"),
    (
      r#"{"what":"events","rows":201}"#,
      "'rows' 201 is past the 200 a read lists",
    ),
    (
      r#"{"what":"events","after_tick":9007199254740992}"#,
      "9007199254740992 is no tick",
    ),
  ] {
    let text: String = refuse(&mut server, "game_read", arguments);

    assert!(
      text.starts_with(&format!("{}{refusal}", GameFailure::BRIDGE)),
      "{arguments}: {text}"
    );
  }

  assert!(refuse(&mut server, "game_read", r#"{"what":"alife","rows":200}"#).contains("no game runs"));
}

#[test]
fn refuses_an_argument_a_tools_schema_does_not_name_naming_those_it_does() {
  let mut server: McpServer = server();

  for (name, arguments, refusal) in [
    (
      "game_read",
      r#"{"what":"frame","second":3}"#,
      "game_read takes no argument second; it takes ",
    ),
    (
      "game_wait",
      r#"{"ticks":10,"timeout":5000}"#,
      "game_wait takes no argument timeout; it takes ",
    ),
    (
      "game_capture",
      r#"{"path":"a.png"}"#,
      "game_capture takes no argument path; it takes mode",
    ),
    (
      "game_errors",
      r#"{"since":"x"}"#,
      "game_errors takes no argument since; it takes after",
    ),
    (
      "game_quit",
      r#"{"now":true}"#,
      "game_quit takes no argument now; it takes none",
    ),
  ] {
    let text: String = refuse(&mut server, name, arguments);

    assert!(
      text.starts_with(&format!("{}{refusal}", GameFailure::BRIDGE)),
      "{name}: {text}"
    );
  }
}

#[test]
fn refuses_input_out_of_bounds_before_a_game_is_asked() {
  let mut server: McpServer = server();

  for (arguments, refusal) in [
    // A count past `f32`'s range would turn infinite and reach the game as null; one past the bound turns no look.
    (
      r#"{"inputs":[{"type":"turn","dx":1e39}]}"#,
      "a mouse count of inf is past",
    ),
    (
      r#"{"inputs":[{"type":"move","dy":-200000}]}"#,
      "a mouse count of -200000 is past",
    ),
    (
      r#"{"inputs":[{"type":"move","x":5}]}"#,
      "a move places the pointer by both x and y",
    ),
    (
      r#"{"inputs":[{"type":"wheel","dy":5000}]}"#,
      "a wheel's 5000 lines are past",
    ),
    (
      r#"{"inputs":[{"type":"click","x":1e7,"y":1}]}"#,
      "a place of 10000000 in the window is past",
    ),
    (
      r#"{"inputs":[{"type":"wait","ms":15000},{"type":"turn","ms":6000}]}"#,
      "run past 20 s",
    ),
  ] {
    let text: String = refuse(&mut server, "game_input", arguments);

    assert!(
      text.starts_with(GameFailure::BRIDGE) && text.contains(refusal),
      "{arguments}: {text}"
    );
  }

  // A turn in bounds reaches the bridge, which has no game to ask.
  assert!(
    refuse(
      &mut server,
      "game_input",
      r#"{"inputs":[{"type":"turn","dx":628,"ms":1000}]}"#
    )
    .contains("no game runs")
  );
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
    let text: String = refuse(&mut server, "game_wait", arguments);

    assert!(text.contains(refusal), "{arguments}: {text}");
  }

  // A goal in bounds reaches the bridge, which has no game to ask.
  assert!(refuse(&mut server, "game_wait", r#"{"ticks":10,"timeout_ms":120000}"#).contains("no game runs"));
}

#[test]
fn says_who_refused_once_and_with_no_second_prefix() {
  let mut server: McpServer = server();

  for (name, arguments) in [
    ("game_read", r#"{"what":"status"}"#),
    ("game_read", r#"{"what":"alife","rows":201}"#),
    ("game_start", r#"{"root":"r"}"#),
    ("game_start", r#"{"root":"r","level":"l","arguments":[]}"#),
    ("game_log", r#"{"lines":0}"#),
    ("game_errors", "{}"),
    ("game_attach", "{}"),
  ] {
    let text: String = refuse(&mut server, name, arguments);

    assert!(text.starts_with(GameFailure::BRIDGE), "{name}: {text}");
    assert_eq!(text.matches("refused").count(), 1, "{name}: {text}");
    assert!(!text.contains(" error: "), "no error kind follows who refused: {text}");
  }

  assert_eq!(
    GameFailure::Game(String::from("a pose needs a running game")).to_string(),
    "The game refused: a pose needs a running game"
  );
}

/// The variants serde names for `T` in the error an unknown one gets, read from `wrap` of an unknown name.
fn list_variants<T: DeserializeOwned>(wrap: impl Fn(&str) -> Value) -> Vec<String> {
  let error: String = serde_json::from_value::<T>(wrap("no-such-variant"))
    .err()
    .expect("an unknown variant is refused")
    .to_string();
  // `expected `a` or `b`` for two, `expected one of `a`, `b`, `c`` for more.
  let listed: String = error
    .split("expected ")
    .nth(1)
    .expect("the variants are named")
    .trim_start_matches("one of ")
    .replace(" or ", ", ");

  listed
    .split(", ")
    .filter_map(|variant| variant.split('`').nth(1))
    .map(str::to_owned)
    .collect()
}

/// The enum listed in the schema of the tool `tool` at `path`, a JSON pointer.
fn find_enum(tool: &str, path: &str) -> Vec<String> {
  let tools: Value = McpTools::list();
  let schema: &Value = tools
    .as_array()
    .expect("a list")
    .iter()
    .find(|listed| listed["name"] == tool)
    .expect("the tool is listed");

  schema["inputSchema"]
    .pointer(path)
    .and_then(Value::as_array)
    .expect("an enum")
    .iter()
    .filter_map(|value| value.as_str().map(str::to_owned))
    .collect()
}

#[test]
fn lists_in_each_schema_enum_exactly_the_names_its_wire_type_reads() {
  let pairs: [(Vec<String>, Vec<String>); 7] = [
    (
      find_enum("game_capture", "/properties/mode/enum"),
      list_variants::<GameCaptureMode>(|name| json!(name)),
    ),
    (
      find_enum("game_read", "/properties/what/enum"),
      list_variants::<GameReadSubject>(|name| json!({ "what": name })),
    ),
    (
      find_enum("game_read", "/properties/sections/items/enum"),
      list_variants::<GameFrameSection>(|name| json!(name)),
    ),
    (
      find_enum("game_input", "/properties/inputs/items/properties/type/enum"),
      list_variants::<GameInput>(|name| json!({ "type": name })),
    ),
    (
      find_enum("game_pose", "/properties/camera/enum"),
      list_variants::<GamePoseCamera>(|name| json!(name)),
    ),
    (
      find_enum("game_start", "/properties/mode/enum"),
      list_variants::<GameLaunchMode>(|name| json!(name)),
    ),
    (
      find_enum("game_start", "/properties/window_input/enum"),
      list_variants::<GameLaunchWindowInput>(|name| json!(name)),
    ),
  ];

  for (mut listed, mut read) in pairs {
    listed.sort();
    read.sort();
    assert_eq!(listed, read);
  }
}

#[test]
fn closes_every_tools_schema_to_arguments_it_does_not_name() {
  for tool in McpTools::list().as_array().expect("a list") {
    assert_eq!(tool["inputSchema"]["additionalProperties"], false, "{}", tool["name"]);
  }
}
