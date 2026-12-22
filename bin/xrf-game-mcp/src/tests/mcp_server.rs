use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use xrf_game_wire::{
  GameAvailability, GameCaptureMode, GameConsoleCommandDescription, GameDescription, GameInput, GameLaunch,
  GameLaunchMode, GameLaunchVerbDescription, GameLaunchWindowInput, GameReadDescription, GameRequestKind,
  GameWaitRequest, GameWaitUntil,
};
use xrf_testing::SnapshotFile;

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_described::GameDescribed;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::game_help_child::GameHelpChild;
use crate::bridge::log::game_log_mark::GameLogMark;
use crate::bridge::log::game_log_query::GameLogQuery;
use crate::bridge::log::game_logs::GameLogs;
use crate::server::mcp_read_tool::McpReadTool;
use crate::server::mcp_server::McpServer;
use crate::server::mcp_tools::McpTools;
use crate::tests::fixtures::{describe, describe_pose, describe_start, read_pinned_description};

/// The farthest a pose's coordinate stands from the origin on each axis, as the game describes `camera pose`.
const MOST_POSE_COORDINATE: f64 = 100_000.0;

/// A bridge over no game, listing from a description of `camera pose` alone, as the game describes it.
fn server() -> McpServer {
  McpServer::new(
    GameBridge::new(PathBuf::from("no-such-game.exe"), GameLogs::new(Vec::new()), Vec::new())
      .with_description(Some(describe(vec![describe_pose()]))),
  )
}

/// The pinned description's reads, their tool made.
fn read_tool() -> Value {
  McpReadTool::of(&read_pinned_description().reads)
    .expect("the game describes reads")
    .create_tool()
}

/// The tools that server lists.
fn list_tools() -> Value {
  McpTools::new(Some(&GameDescribed::new(describe(vec![describe_pose()]))), true)
    .list()
    .clone()
}

fn answer(server: &mut McpServer, line: &str) -> Value {
  server.handle_line(line).expect("a request is answered")
}

/// Calls tool `name` with `arguments`, returning its text and whether it failed.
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

/// Calls tool `name` with `arguments`, which must fail, returning its text.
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
      "game_verify_replay",
      "game_attach",
      "game_detach",
      "game_input",
      "game_console",
      "game_wait",
      "game_capture",
      "game_log",
      "game_errors",
      "game_quit",
      "game_read",
      "game_pose"
    ]
  );
  assert!(
    server
      .handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#)
      .is_none()
  );
}

#[test]
fn keeps_the_tools_it_lists_as_their_snapshot() {
  let mut server: McpServer = server();
  let listed: Value = answer(&mut server, r#"{"jsonrpc":"2.0","id":"a","method":"tools/list"}"#);
  let snapshot: String = serde_json::to_string_pretty(&listed["result"]).expect("the list writes");

  SnapshotFile::new(
    concat!(env!("CARGO_MANIFEST_DIR"), "/src/tests/snapshots/tools_list.json"),
    format!("{snapshot}\n"),
  )
  .keep();
}

#[test]
fn fails_a_call_as_a_tool_result_and_an_unknown_method_or_tool_as_an_error() {
  let mut server: McpServer = server();

  assert!(refuse(&mut server, "game_read", r#"{"what":"status"}"#).contains("no game runs"));
  assert!(refuse(&mut server, "game_read", r#"{"what":"dreams"}"#).contains("'what' names the read"));
  assert!(
    refuse(&mut server, "game_pose", r#"{"position":[1,2]}"#).contains("no game runs"),
    "a pose's values are the game's to judge"
  );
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
fn leaves_an_exposed_commands_values_to_the_game_refusing_only_an_argument_its_schema_does_not_name() {
  let mut server: McpServer = server();

  for (arguments, refusal) in [
    (
      r#"{"position":[1,2,3],"camera":"free"}"#,
      "game_pose takes no argument camera; it takes fade, free, position, target",
    ),
    ("[1,2,3]", "game_pose's arguments must be an object"),
  ] {
    let text: String = refuse(&mut server, "game_pose", arguments);

    assert!(
      text.starts_with(&format!("{}{refusal}", GameFailure::BRIDGE)),
      "{arguments}: {text}"
    );
  }

  // Values past their bounds, of another kind or left out reach the game, whose console refuses them; here none runs.
  for arguments in [
    r#"{"position":[1e39,0,0],"target":[1,2,4],"free":true}"#,
    r#"{"position":[1,"a",2]}"#,
    r#"{"target":[1,2,4]}"#,
    r#"{"position":[1,2,3],"free":"yes"}"#,
    r#"{"position":[1,2,3],"target":[1,2,4]}"#,
    r#"{"position":[100000,-100000,0],"free":true,"fade":true}"#,
  ] {
    assert!(
      refuse(&mut server, "game_pose", arguments).contains("no game runs"),
      "{arguments}"
    );
  }
}

/// An exposed command's tool is written from what the game describes of it, so the tool and the console's help say the
/// same: its name `game_` and the command's exposed call, its schemas the command's input and answer, its description
/// its help line. A call whose tool the bridge has already is left out.
#[test]
fn lists_one_tool_per_command_its_description_offers_as_one_after_its_own() {
  let spin: GameConsoleCommandDescription = GameConsoleCommandDescription {
    name: String::from("camera spin"),
    about: String::from("spins the camera"),
    availability: GameAvailability::Development,
    usage: String::new(),
    input: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
    exposure: Some(String::from("spin")),
    answer: None,
  };
  let free: GameConsoleCommandDescription = GameConsoleCommandDescription {
    name: String::from("camera free"),
    exposure: None,
    ..spin.clone()
  };
  let quit: GameConsoleCommandDescription = GameConsoleCommandDescription {
    name: String::from("quit"),
    exposure: Some(String::from("quit")),
    ..spin.clone()
  };
  let tools: McpTools = McpTools::new(
    Some(&GameDescribed::new(describe(vec![free, describe_pose(), quit, spin]))),
    true,
  );
  let listed: &[Value] = tools.list().as_array().expect("a list");
  let names: Vec<&str> = listed.iter().filter_map(|tool| tool["name"].as_str()).collect();
  let find = |name: &str| listed.iter().find(|tool| tool["name"] == name).expect("listed");

  assert_eq!(
    names[names.len() - 2..],
    ["game_pose", "game_spin"],
    "after its own and the reads', in the description's order, a command exposed as no call left out"
  );
  assert_eq!(
    names.iter().filter(|name| **name == "game_quit").count(),
    1,
    "a call named as a tool of the bridge's own is left out"
  );
  assert_eq!(find("game_pose")["inputSchema"], describe_pose().input);
  assert_eq!(find("game_pose").get("outputSchema"), describe_pose().answer.as_ref());
  assert_eq!(
    find("game_pose")["description"].as_str(),
    Some(format!("camera pose {} - {}", describe_pose().usage, describe_pose().about).as_str())
  );
  assert_eq!(
    find("game_spin")["description"],
    json!("camera spin - spins the camera")
  );
  assert_eq!(find("game_spin").get("outputSchema"), None, "it answers lines alone");
  assert_eq!(
    find_schema("game_pose")["required"],
    json!(["position"]),
    "a pose's target is optional"
  );

  // No game built, nothing described: the bridge's own tools alone.
  let own: McpTools = McpTools::new(None, true);

  assert_eq!(own.list().as_array().map(Vec::len), Some(names.len() - 3));
  assert!(
    !own
      .list()
      .as_array()
      .expect("a list")
      .iter()
      .any(|tool| tool["name"] == McpReadTool::NAME),
    "no game, no reads to offer"
  );
  assert_eq!(own.get_digest(), None);
}

/// A development run lists every exposed command's tool; a release run only those its description says it runs, its
/// own tools all the same.
#[test]
fn lists_a_release_run_only_the_exposed_commands_available_in_it() {
  let spin: GameConsoleCommandDescription = GameConsoleCommandDescription {
    name: String::from("camera spin"),
    about: String::from("spins the camera"),
    availability: GameAvailability::Release,
    usage: String::new(),
    input: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
    exposure: Some(String::from("spin")),
    answer: None,
  };
  let described: GameDescribed = GameDescribed::new(describe(vec![describe_pose(), spin]));
  let names = |is_development: bool| {
    McpTools::new(Some(&described), is_development)
      .list()
      .as_array()
      .expect("a list")
      .iter()
      .filter_map(|tool| tool["name"].as_str().map(String::from))
      .collect::<Vec<String>>()
  };
  // The bridge's own tools, then the reads' one, which any run answers.
  let own: usize = McpTools::new(None, false).list().as_array().map_or(0, Vec::len) + 1;

  assert_eq!(describe_pose().availability, GameAvailability::Development);
  assert_eq!(names(true)[own..], ["game_pose", "game_spin"]);
  assert_eq!(names(false)[own..], ["game_spin"], "the development command left out");
  assert_eq!(
    names(false)[..own],
    names(true)[..own],
    "its own tools and the reads in any run"
  );
  assert!(!McpTools::new(Some(&described), false).is_development());
}

/// The fixture the bridge's tests list from is `camera pose` as the game's pinned description holds it.
#[test]
fn holds_the_pose_it_lists_from_as_the_game_describes_it() {
  let pinned: GameDescription = read_pinned_description();
  let offered: Vec<&GameConsoleCommandDescription> = pinned
    .console
    .commands
    .iter()
    .filter(|command| command.exposure.is_some())
    .collect();

  assert_eq!(offered, [&describe_pose()]);
  assert_eq!(pinned.format_version, GameDescription::FORMAT_VERSION);
}

/// The fixture's `start` is the game's pinned description's, its arguments and their values as the game lists them.
#[test]
fn holds_the_start_it_enumerates_from_as_the_game_describes_it() {
  let pinned: GameDescription = read_pinned_description();
  let start: &GameLaunchVerbDescription = pinned
    .launch
    .verbs
    .iter()
    .find(|verb| verb.name == GameLaunch::START_VERB)
    .expect("the game describes its start");

  assert_eq!(
    GameLaunchVerbDescription {
      options: Vec::new(),
      ..start.clone()
    },
    describe_start()
  );
}

/// `game_start`'s difficulty is enumerated by the values the game's `start` lists for it, none the bridge's own; with
/// no game described it is the bounded name the game judges.
#[test]
fn enumerates_a_starts_difficulty_by_the_values_the_game_describes() {
  let listed: Vec<String> = describe_start()
    .arguments
    .into_iter()
    .find(|argument| argument.name == "difficulty")
    .expect("the start takes a difficulty")
    .possible_values;

  assert!(!listed.is_empty());
  assert_eq!(find_enum("game_start", "/properties/difficulty/enum"), listed);

  let own: McpTools = McpTools::new(None, true);
  let difficulty: &Value = own
    .list()
    .as_array()
    .and_then(|tools| tools.iter().find(|tool| tool["name"] == "game_start"))
    .map(|tool| &tool["inputSchema"]["properties"]["difficulty"])
    .expect("game_start takes a difficulty");

  assert_eq!(difficulty.get("enum"), None);
  assert_eq!(difficulty["maxLength"], json!(GameLaunch::LONGEST_NAME));
}

#[test]
fn says_why_a_game_that_cannot_describe_itself_leaves_the_bridges_own_tools_alone() {
  let missing: String =
    GameHelpChild::describe(Path::new("no-such-game.exe"), GameHelpChild::WAIT).expect_err("no game is built");

  assert!(missing.starts_with("it cannot start: "), "{missing}");

  // The warning names the game and the reason once each, and what lists the game's tools.
  let warning: String = GameBridge::describe_own_tools_alone(Path::new("no-such-game.exe"), &missing);

  assert!(
    warning.starts_with(&format!(
      "The bridge lists its own tools alone, as the game 'no-such-game.exe' does not describe itself: {missing}. "
    )),
    "{warning}"
  );
  assert!(
    warning.ends_with("Build it with `cargo make build-game` in xrf-tools; the next game_start lists its tools"),
    "{warning}"
  );

  // A program that is no game refuses the words and exits otherwise than with 0.
  let this: PathBuf = std::env::current_exe().expect("this executable");
  let refused: String = GameHelpChild::describe(&this, GameHelpChild::WAIT).expect_err("no game");

  assert!(refused.starts_with("`help --json` exited with"), "{refused}");
  assert_eq!(
    GameDescribed::read(json!({
      "format_version": GameDescription::FORMAT_VERSION + 1,
      "launch": { "options": [], "verbs": [] },
      "console": { "commands": [] },
      "reads": []
    })),
    Err(format!(
      "it is in format {}, and this bridge reads {}",
      GameDescription::FORMAT_VERSION + 1,
      GameDescription::FORMAT_VERSION
    ))
  );
}

#[test]
fn refuses_an_argument_the_read_named_does_not_take_and_no_read_at_all_before_a_game_is_asked() {
  let mut server: McpServer = server();
  let unnamed: &str =
    "'what' names the read, one of status, alife, events, find, object, paths, falls, frame, weather, sound";

  for (arguments, refusal) in [
    (
      r#"{"what":"alife","voices":3}"#,
      "game_read alife takes no argument voices; it takes rows",
    ),
    (
      r#"{"what":"status","rows":5}"#,
      "game_read status takes no argument rows; it takes none",
    ),
    (
      r#"{"what":"frame","second":3}"#,
      "game_read frame takes no argument second; it takes seconds, sections",
    ),
    (r#"{"what":"dreams"}"#, unnamed),
    (r#"{"what":5}"#, unnamed),
    ("[5]", "game_read's arguments must be an object"),
    ("{}", unnamed),
  ] {
    assert_eq!(
      refuse(&mut server, "game_read", arguments),
      format!("{}{refusal}", GameFailure::BRIDGE),
      "{arguments}"
    );
  }

  // Values past their bounds or left out reach the game, which reads them by the read's signature; here none runs.
  for arguments in [
    r#"{"what":"alife","rows":201}"#,
    r#"{"what":"find"}"#,
    r#"{"what":"frame","sections":["shadows"]}"#,
    r#"{"what":"alife","rows":200}"#,
  ] {
    assert!(
      refuse(&mut server, "game_read", arguments).contains("no game runs"),
      "{arguments}"
    );
  }
}

/// The tool is written from the description alone: its `what` the reads, its text what the game says of each, its
/// arguments theirs, each with the schema the game gives it.
#[test]
fn writes_the_reads_tool_from_what_the_game_describes() {
  let reads: Vec<GameReadDescription> = read_pinned_description().reads;
  let tool: Value = read_tool();
  let text: &str = tool["description"].as_str().expect("a description");
  let properties: &Value = &tool["inputSchema"]["properties"];
  let names: Vec<&str> = reads.iter().map(|read| read.name.as_str()).collect();

  assert_eq!(properties["what"]["enum"], json!(names));
  assert_eq!(tool["inputSchema"]["required"], json!(["what"]));

  for read in &reads {
    assert!(
      text.contains(&format!("\n- `{}`: {}.", read.name, read.about)),
      "{text}"
    );

    for (argument, described) in read.input["properties"].as_object().expect("an object of arguments") {
      let listed: &Value = &properties[argument];

      assert!(
        listed["description"]
          .as_str()
          .is_some_and(|listed| listed.contains(&format!(
            "{}: {}",
            read.name,
            described["description"].as_str().expect("a description")
          ))),
        "{argument} says what {} takes it for: {listed}",
        read.name
      );

      for (keyword, value) in described.as_object().expect("a schema") {
        if keyword != "description" {
          assert_eq!(&listed[keyword], value, "{argument} {keyword} of {}", read.name);
        }
      }
    }
  }
}

/// A read a game adds is offered and taken with nothing of the bridge's changed.
#[test]
fn offers_a_read_only_the_game_knows_of_and_asks_for_it_by_its_name() {
  let mut reads: Vec<GameReadDescription> = read_pinned_description().reads;

  reads.push(GameReadDescription {
    name: String::from("quests"),
    about: String::from("the quests taken"),
    input: json!({
      "type": "object",
      "properties": {
        "rows": { "type": "integer", "minimum": 0, "maximum": 200, "description": "Quests listed" },
        "giver": { "type": "string", "maxLength": 64, "description": "Who gave them" }
      },
      "additionalProperties": false
    }),
  });

  let tool: McpReadTool = McpReadTool::of(&reads).expect("reads to offer");
  let listed: Value = tool.create_tool();
  let properties: &Value = &listed["inputSchema"]["properties"];

  assert_eq!(properties["what"]["enum"][10], json!("quests"));
  assert!(
    listed["description"]
      .as_str()
      .is_some_and(|text| text.ends_with("\n- `quests`: the quests taken."))
  );
  assert_eq!(
    properties["giver"],
    json!({ "type": "string", "maxLength": 64, "description": "quests: Who gave them" })
  );
  assert!(
    properties["rows"]["description"]
      .as_str()
      .is_some_and(|text| text.starts_with("alife: ") && text.ends_with("; quests: Quests listed"))
  );
  assert_eq!(
    tool
      .create_request(&json!({ "what": "quests", "giver": "sidorovich" }))
      .expect("a request"),
    GameRequestKind::Read {
      name: String::from("quests"),
      values: json!({ "giver": "sidorovich" }),
    }
  );
  assert!(
    McpReadTool::of(&[]).is_none(),
    "a game describing no read is offered none"
  );
}

#[test]
fn refuses_an_argument_a_tools_schema_does_not_name_naming_those_it_does() {
  let mut server: McpServer = server();

  for (name, arguments, refusal) in [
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
fn refuses_an_argument_the_input_step_does_not_take_before_a_game_is_asked() {
  assert_eq!(
    refuse(
      &mut server(),
      "game_input",
      r#"{"inputs":[{"type":"press","key":"W","ms":2000}]}"#
    ),
    format!(
      "{}the arguments do not read: unknown field `ms`, expected `key`",
      GameFailure::BRIDGE
    )
  );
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
      "name exactly one of 'tick', 'ticks', 'game_seconds', 'log', 'flow', 'level_loaded' or 'level_active' to wait \
       for, not 0",
    ),
    (r#"{"tick":5,"log":"paused"}"#, "not 2"),
    (r#"{"tick":5,"flow":"menu"}"#, "not 2"),
    // Read as the wire reads a wait, so the refusal is the wire's own.
    (r#"{"flow":"lobby"}"#, "unknown variant `lobby`"),
    (r#"{"tick":-1}"#, "invalid value: integer `-1`, expected u64"),
    (r#"{"ticks":1.5}"#, "invalid type: floating point `1.5`, expected u64"),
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
      "invalid type: floating point `1e+30`, expected u64",
    ),
  ] {
    let text: String = refuse(&mut server, "game_wait", arguments);

    assert!(text.contains(refusal), "{arguments}: {text}");
  }

  // A goal in bounds reaches the bridge, which has no game to ask.
  assert!(refuse(&mut server, "game_wait", r#"{"ticks":10,"timeout_ms":120000}"#).contains("no game runs"));
}

#[test]
fn refuses_a_replay_verification_that_cannot_start_before_any_game_starts() {
  let mut server: McpServer = server();

  for (arguments, refusal) in [
    (r#"{"root":"r"}"#, "'replay' names the recording to verify"),
    (
      r#"{"root":"r","replay":"a.jsonl","timeout_s":0}"#,
      "'timeout_s' must be a whole number from 1 to 3600",
    ),
    (
      r#"{"root":"r","replay":"a.jsonl","timeout_s":3601}"#,
      "'timeout_s' must be a whole number from 1 to 3600",
    ),
    (
      r#"{"root":"r","replay":"a.jsonl","headless":false,"set":["nopath"]}"#,
      "'set' entry 'nopath' is not path=value",
    ),
    (
      r#"{"root":"r","replay":"a.jsonl","spawn":"all"}"#,
      "game_verify_replay takes no argument spawn",
    ),
  ] {
    let text: String = refuse(&mut server, "game_verify_replay", arguments);

    assert!(
      text.starts_with(&format!("{}{refusal}", GameFailure::BRIDGE)),
      "{arguments}: {text}"
    );
  }

  // Options that cannot go together are the game's to refuse: they reach the executable, which does not exist.
  for (tool, arguments) in [
    ("game_start", r#"{"root":"r","fast_forward":true}"#),
    (
      "game_verify_replay",
      r#"{"root":"r","replay":"a.jsonl","record":"a.jsonl"}"#,
    ),
  ] {
    assert!(
      refuse(&mut server, tool, arguments).contains("cannot start"),
      "{tool} {arguments}"
    );
  }
}

#[test]
fn says_who_refused_once_and_with_no_second_prefix() {
  let mut server: McpServer = server();

  for (name, arguments) in [
    ("game_read", r#"{"what":"status"}"#),
    ("game_read", r#"{"what":"alife","voices":3}"#),
    ("game_start", r#"{"root":"r","spawn":"l","seed":9007199254740992}"#),
    ("game_start", r#"{"root":"r","spawn":"l","arguments":[]}"#),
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
  assert_eq!(
    GameFailure::refused_start(Some(String::from("error: 'seed' is of the game started at once"))).to_string(),
    "The game refused its start: error: 'seed' is of the game started at once"
  );
  assert_eq!(
    GameFailure::refused_start(None).to_string(),
    "The game refused its start: it said nothing on standard error"
  );
  // A check that did not pass says so in its own sentence, nobody having refused.
  assert_eq!(
    GameFailure::Check(String::from("The replay parted from its recording")).to_string(),
    "The replay parted from its recording"
  );
}

/// Returns the variants serde lists for `T` when `wrap` gives an unknown name.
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

/// Returns the enum in tool `tool`'s schema at JSON pointer `path`.
fn find_enum(tool: &str, path: &str) -> Vec<String> {
  let tools: Value = list_tools();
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
  let pairs: [(Vec<String>, Vec<String>); 4] = [
    (
      find_enum("game_capture", "/properties/mode/enum"),
      list_variants::<GameCaptureMode>(|name| json!(name)),
    ),
    (
      find_enum("game_input", "/properties/inputs/items/properties/type/enum"),
      list_variants::<GameInput>(|name| json!({ "type": name })),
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

/// Returns tool `tool`'s argument schema.
fn find_schema(tool: &str) -> Value {
  list_tools()
    .as_array()
    .expect("a list")
    .iter()
    .find(|listed| listed["name"] == tool)
    .expect("the tool is listed")["inputSchema"]
    .clone()
}

/// Collects every number and text property of `schema` at JSON pointer `path`, including item properties, that does not
/// list its values.
fn list_scalars(schema: &Value, path: &str, scalars: &mut Vec<String>) {
  if let Some(properties) = schema["properties"].as_object() {
    for (name, property) in properties {
      list_scalars(property, &format!("{path}/properties/{name}"), scalars);
    }
  }

  if schema.get("items").is_some() {
    list_scalars(&schema["items"], &format!("{path}/items"), scalars);
  }

  let is_scalar: bool = ["number", "integer", "string"].contains(&schema["type"].as_str().unwrap_or_default());

  if is_scalar && schema.get("enum").is_none() {
    scalars.push(path.to_owned());
  }
}

#[test]
fn states_in_each_schema_every_bound_the_wire_refuses_past_as_the_wires_own_constant() {
  // Each bounded field: its tool, where its schema stands, the keyword stating the bound, and the wire's constant.
  let bounds: Vec<(&str, &str, &str, f64)> = vec![
    (
      "game_start",
      "/properties/root",
      "maxLength",
      GameLaunch::LONGEST_PATH as f64,
    ),
    (
      "game_start",
      "/properties/spawn",
      "maxLength",
      GameLaunch::LONGEST_NAME as f64,
    ),
    (
      "game_start",
      "/properties/difficulty",
      "maxLength",
      GameLaunch::LONGEST_NAME as f64,
    ),
    (
      "game_start",
      "/properties/seed",
      "maximum",
      GameLaunch::MOST_SEED as f64,
    ),
    (
      "game_start",
      "/properties/replay",
      "maxLength",
      GameLaunch::LONGEST_PATH as f64,
    ),
    (
      "game_start",
      "/properties/load",
      "maxLength",
      GameLaunch::LONGEST_PATH as f64,
    ),
    (
      "game_start",
      "/properties/record",
      "maxLength",
      GameLaunch::LONGEST_PATH as f64,
    ),
    (
      "game_start",
      "/properties/preset",
      "maxLength",
      GameLaunch::LONGEST_NAME as f64,
    ),
    (
      "game_start",
      "/properties/set",
      "maxItems",
      GameLaunch::MOST_SETS as f64,
    ),
    (
      "game_start",
      "/properties/set/items",
      "maxLength",
      GameLaunch::LONGEST_SET as f64,
    ),
    (
      "game_verify_replay",
      "/properties/root",
      "maxLength",
      GameLaunch::LONGEST_PATH as f64,
    ),
    (
      "game_verify_replay",
      "/properties/replay",
      "maxLength",
      GameLaunch::LONGEST_PATH as f64,
    ),
    (
      "game_verify_replay",
      "/properties/record",
      "maxLength",
      GameLaunch::LONGEST_PATH as f64,
    ),
    (
      "game_verify_replay",
      "/properties/preset",
      "maxLength",
      GameLaunch::LONGEST_NAME as f64,
    ),
    (
      "game_verify_replay",
      "/properties/set/items",
      "maxLength",
      GameLaunch::LONGEST_SET as f64,
    ),
    (
      "game_verify_replay",
      "/properties/timeout_s",
      "maximum",
      McpTools::MOST_REPLAY_WAIT_S as f64,
    ),
    (
      "game_pose",
      "/properties/position/items",
      "maximum",
      MOST_POSE_COORDINATE,
    ),
    (
      "game_pose",
      "/properties/position/items",
      "minimum",
      -MOST_POSE_COORDINATE,
    ),
    ("game_pose", "/properties/target/items", "maximum", MOST_POSE_COORDINATE),
    (
      "game_pose",
      "/properties/target/items",
      "minimum",
      -MOST_POSE_COORDINATE,
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/dx",
      "maximum",
      f64::from(GameInput::MOST_COUNTS),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/dx",
      "minimum",
      -f64::from(GameInput::MOST_COUNTS),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/dy",
      "maximum",
      f64::from(GameInput::MOST_COUNTS),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/dy",
      "minimum",
      -f64::from(GameInput::MOST_COUNTS),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/x",
      "maximum",
      f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/x",
      "minimum",
      -f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/y",
      "maximum",
      f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/y",
      "minimum",
      -f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/to_x",
      "maximum",
      f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/to_x",
      "minimum",
      -f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/to_y",
      "maximum",
      f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/to_y",
      "minimum",
      -f64::from(GameInput::MOST_PLACE),
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/ms",
      "maximum",
      GameInput::LONGEST.as_millis() as f64,
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/key",
      "maxLength",
      GameInput::MOST_KEY_CHARS as f64,
    ),
    (
      "game_input",
      "/properties/inputs/items/properties/text",
      "maxLength",
      GameInput::MOST_TEXT_CHARS as f64,
    ),
    (
      "game_console",
      "/properties/line",
      "maxLength",
      GameRequestKind::MOST_LINE_CHARS as f64,
    ),
    (
      "game_wait",
      "/properties/log",
      "maxLength",
      GameWaitUntil::LONGEST_TEXT as f64,
    ),
    (
      "game_wait",
      "/properties/level_loaded",
      "maxLength",
      GameWaitUntil::LONGEST_TEXT as f64,
    ),
    (
      "game_wait",
      "/properties/level_active",
      "maxLength",
      GameWaitUntil::LONGEST_TEXT as f64,
    ),
    (
      "game_wait",
      "/properties/console",
      "maxLength",
      GameRequestKind::MOST_LINE_CHARS as f64,
    ),
    (
      "game_wait",
      "/properties/timeout_ms",
      "maximum",
      GameWaitRequest::MOST_TIMEOUT_MS as f64,
    ),
    (
      "game_start",
      "/properties/save_every",
      "maximum",
      GameLaunch::MOST_SAVE_EVERY as f64,
    ),
    (
      "game_verify_replay",
      "/properties/save_every",
      "maximum",
      GameLaunch::MOST_SAVE_EVERY as f64,
    ),
    (
      "game_log",
      "/properties/lines",
      "maximum",
      GameLogQuery::MOST_LINES as f64,
    ),
    (
      "game_log",
      "/properties/match",
      "maxLength",
      GameLogQuery::LONGEST_MATCH as f64,
    ),
    (
      "game_log",
      "/properties/after",
      "maxLength",
      GameLogMark::LONGEST as f64,
    ),
    (
      "game_errors",
      "/properties/after",
      "maxLength",
      GameLogMark::LONGEST as f64,
    ),
  ];
  // The fields the wire takes at any size: a wait's goal, which the wait's own timeout ends however far it lies.
  let unbounded: [(&str, &str); 3] = [
    ("game_wait", "/properties/tick"),
    ("game_wait", "/properties/ticks"),
    ("game_wait", "/properties/game_seconds"),
  ];

  for (tool, path, keyword, constant) in &bounds {
    let stated: Option<f64> = find_schema(tool)
      .pointer(&format!("{path}/{keyword}"))
      .and_then(Value::as_f64);

    assert_eq!(stated, Some(*constant), "{tool} {path} {keyword}");
  }

  // Every number and text an argument takes is bounded as above, or taken at any size on purpose; the reads' tool
  // states the bounds the game gives.
  for tool in list_tools()
    .as_array()
    .expect("a list")
    .iter()
    .filter(|tool| tool["name"] != McpReadTool::NAME)
  {
    let name: &str = tool["name"].as_str().expect("a name");
    let mut scalars: Vec<String> = Vec::new();

    list_scalars(&tool["inputSchema"], "", &mut scalars);

    for path in scalars {
      let is_listed: bool = bounds
        .iter()
        .any(|(tool, bounded, keyword, _)| *tool == name && *bounded == path && keyword.starts_with("max"))
        || unbounded.contains(&(name, path.as_str()));

      assert!(is_listed, "{name} {path} states no bound and is not taken at any size");
    }
  }

  // At its bound a value is taken as far as the bridge goes, and one past it refused by the bridge.
  let mut server: McpServer = server();
  let input = |step: Value| json!({ "inputs": [step] }).to_string();
  let probes: Vec<(&str, String, String)> = vec![
    (
      "game_input",
      input(json!({ "type": "move", "dx": 1, "dy": GameInput::MOST_COUNTS })),
      input(json!({ "type": "move", "dx": 1, "dy": GameInput::MOST_COUNTS + 1.0 })),
    ),
    (
      "game_input",
      input(json!({ "type": "drag", "x": -GameInput::MOST_PLACE, "y": 0, "to_x": 0, "to_y": GameInput::MOST_PLACE })),
      input(json!({ "type": "drag", "x": 0, "y": 0, "to_x": GameInput::MOST_PLACE + 1.0, "to_y": 0 })),
    ),
    (
      "game_input",
      input(json!({ "type": "wait", "ms": GameInput::LONGEST.as_millis() as u64 })),
      input(json!({ "type": "wait", "ms": GameInput::LONGEST.as_millis() as u64 + 1 })),
    ),
    (
      "game_input",
      input(json!({ "type": "wheel", "dy": GameInput::MOST_WHEEL_LINES })),
      input(json!({ "type": "wheel", "dy": GameInput::MOST_WHEEL_LINES + 1.0 })),
    ),
    (
      "game_wait",
      json!({ "log": "x".repeat(GameWaitUntil::LONGEST_TEXT) }).to_string(),
      json!({ "log": "x".repeat(GameWaitUntil::LONGEST_TEXT + 1) }).to_string(),
    ),
    (
      "game_input",
      input(json!({ "type": "press", "key": "x".repeat(GameInput::MOST_KEY_CHARS) })),
      input(json!({ "type": "press", "key": "x".repeat(GameInput::MOST_KEY_CHARS + 1) })),
    ),
    (
      "game_input",
      input(json!({ "type": "text", "text": "x".repeat(GameInput::MOST_TEXT_CHARS) })),
      input(json!({ "type": "text", "text": "x".repeat(GameInput::MOST_TEXT_CHARS + 1) })),
    ),
    (
      "game_console",
      json!({ "line": "x".repeat(GameRequestKind::MOST_LINE_CHARS) }).to_string(),
      json!({ "line": "x".repeat(GameRequestKind::MOST_LINE_CHARS + 1) }).to_string(),
    ),
    (
      "game_wait",
      json!({ "ticks": 1, "console": "x".repeat(GameRequestKind::MOST_LINE_CHARS) }).to_string(),
      json!({ "ticks": 1, "console": "x".repeat(GameRequestKind::MOST_LINE_CHARS + 1) }).to_string(),
    ),
  ];

  for (tool, at, past) in probes {
    assert!(refuse(&mut server, tool, &at).contains("no game runs"), "{tool} {at}");
    assert!(
      refuse(&mut server, tool, &past).starts_with(GameFailure::BRIDGE),
      "{tool} {past}"
    );
  }
}

#[test]
fn closes_every_tools_schema_to_arguments_it_does_not_name() {
  for tool in list_tools().as_array().expect("a list") {
    assert_eq!(tool["inputSchema"]["additionalProperties"], false, "{}", tool["name"]);
  }
}

#[test]
fn leaves_a_preset_or_settings_beside_a_headless_replay_verification_to_the_game_and_refuses_a_mistyped_headless() {
  let mut server: McpServer = server();

  assert!(
    refuse(
      &mut server,
      "game_verify_replay",
      r#"{"root":"r","replay":"a.jsonl","headless":"yes"}"#
    )
    .starts_with(&format!("{}'headless' must be true or false", GameFailure::BRIDGE))
  );

  // Headless or windowed, a preset and settings reach the executable, which does not exist: the game judges them.
  for arguments in [
    r#"{"root":"r","replay":"a.jsonl","preset":"high"}"#,
    r#"{"root":"r","replay":"a.jsonl","headless":true,"set":["view.x=1"]}"#,
    r#"{"root":"r","replay":"a.jsonl","headless":false,"preset":"high","set":["view.x=1"]}"#,
  ] {
    assert!(
      refuse(&mut server, "game_verify_replay", arguments).contains("cannot start"),
      "{arguments}"
    );
  }
}

#[test]
fn takes_headless_on_a_replay_verification_alone_never_on_a_start_of_a_driven_game() {
  assert_eq!(
    find_schema("game_verify_replay").pointer("/properties/headless/type"),
    Some(&json!("boolean"))
  );
  assert_eq!(find_schema("game_start").pointer("/properties/headless"), None);
  assert!(
    refuse(
      &mut server(),
      "game_start",
      r#"{"root":"r","replay":"a.jsonl","headless":true}"#
    )
    .starts_with(&format!("{}game_start takes no argument headless", GameFailure::BRIDGE))
  );
}
