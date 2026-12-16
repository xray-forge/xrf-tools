use std::io::{BufRead, BufReader, Cursor, ErrorKind, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::time::{Duration, Instant};
use std::{fs, thread};

use serde_json::{Value, json};
use xrf_game_endpoint::{GameEndpoint, GameEndpointMessage};
use xrf_game_wire::{
  GameAttach, GameAvailability, GameConsoleCommandDescription, GameConsoleResult, GameDescribeResult, GameDescription,
  GameDescriptionDigest, GameReadSubject, GameRequest, GameRequestKind, GameResponse,
};

use crate::bridge::game_attached::GameAttached;
use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_failure::GameFailure;
use crate::bridge::game_process::GameProcess;
use crate::bridge::log::game_logs::GameLogs;
use crate::server::mcp_server::McpServer;
use crate::tests::fixtures::{ExitedProcess, create_directory, describe, describe_pose};

/// Upper bound for every exchange, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(20);

/// Console line the played game answers as a request it cannot read.
const SKEWED: &str = "skewed";

/// What the played game answers `camera pose` with, as the game answers an actor's pose at the tick taking it.
fn create_stood() -> GameConsoleResult {
  GameConsoleResult {
    lines: vec![String::from("Actor stood at x 1.0 y 2.0 z 3.0")],
    value: Some(json!({
      "position": [1.0, 2.0, 3.0],
      "target": null,
      "free": false,
      "taken": 4210,
      "view": "actor"
    })),
  }
}

/// Plays the game behind `endpoint` until `until` or `stop`: answers requests as the game would, including a status
/// with its level, its description, an actor's pose and [`SKEWED`] refused as unreadable, and forwards every message
/// to `taken` in order. The endpoint drops afterwards, as on game exit.
fn play(mut endpoint: GameEndpoint, taken: &Sender<GameEndpointMessage>, stop: &Receiver<()>, until: Instant) {
  while Instant::now() < until && stop.try_recv().is_err() {
    match endpoint.take_message() {
      Some(message) => {
        if let GameEndpointMessage::Request(GameRequest { id, kind }) = &message {
          endpoint.answer(&match kind {
            GameRequestKind::Read {
              subject: GameReadSubject::Status {},
            } => GameResponse::succeed(id, json!({ "level": "zaton" })),
            GameRequestKind::Describe => GameResponse::succeed(id, json!(endpoint.get_described())),
            GameRequestKind::Command { name, .. } if name == "camera pose" => {
              GameResponse::succeed(id, json!(create_stood()))
            }
            // Answered as a game built apart from the bridge reads a kind it does not know.
            GameRequestKind::Console { line } if line == SKEWED => {
              GameRequest::read(&json!({ "id": id, "kind": "pose" }).to_string())
                .expect_err("no request")
                .expect("an id to answer")
            }
            _ => GameResponse::fail(id, String::from("not in this test")),
          });
        }

        let _ = taken.send(message);
      }
      None => thread::sleep(Duration::from_millis(5)),
    }
  }
}

/// Game listening in its own directory named `name`, played on a thread: its attach file, taken messages and stop
/// channel.
struct PlayedGame {
  /// Attach file it wrote.
  file: PathBuf,
  /// Every message taken, in order.
  taken: Receiver<GameEndpointMessage>,
  /// Stops the game.
  stop: Sender<()>,
  /// Game thread.
  thread: thread::JoinHandle<()>,
  /// Listening directory.
  directory: PathBuf,
}

impl PlayedGame {
  /// Starts a development run listening in a directory named for `name`, describing `camera pose` alone as the
  /// bridge's tests list it.
  fn start(name: &str) -> Self {
    Self::start_describing(name, describe(vec![describe_pose()]), true)
  }

  /// Starts a game listening in a directory named for `name`, offering what `description` says, a development run
  /// where `is_development`.
  fn start_describing(name: &str, description: GameDescription, is_development: bool) -> Self {
    let directory: PathBuf = create_directory(&format!("attach-{name}"));
    let described: GameDescribeResult = GameDescribeResult {
      description,
      is_development,
    };
    let endpoint: GameEndpoint = GameEndpoint::listen(&directory, described, Waker::noop().clone()).expect("listening");
    let (sender, taken) = mpsc::channel::<GameEndpointMessage>();
    let (stop, stopped) = mpsc::channel::<()>();
    let until: Instant = Instant::now() + WAIT;

    Self {
      file: directory.join(GameAttach::FILE_NAME),
      taken,
      stop,
      thread: thread::spawn(move || play(endpoint, &sender, &stopped, until)),
      directory,
    }
  }

  /// Reads its attach file.
  fn read_attach(&self) -> GameAttach {
    serde_json::from_slice(&fs::read(&self.file).expect("the attach file")).expect("read")
  }

  /// Creates a bridge using this game's attach file, with this test executable as the game image, listing from the
  /// description of `camera pose` alone.
  fn create_bridge(&self) -> GameBridge {
    GameBridge::new(
      std::env::current_exe().expect("this executable"),
      GameLogs::new(Vec::new()),
      vec![self.file.clone()],
    )
    .with_description(Some(describe(vec![describe_pose()])))
  }

  /// Takes the next message, waiting up to [`WAIT`].
  fn take(&self) -> GameEndpointMessage {
    self.taken.recv_timeout(WAIT).expect("the game took a message")
  }

  /// Stops the game and removes its directory.
  fn stop(self) {
    let _ = self.stop.send(());

    self.thread.join().expect("played");

    let _ = fs::remove_dir_all(&self.directory);
  }
}

#[test]
fn a_bridge_attaches_by_the_token_written_beside_the_game_and_a_stranger_does_not() {
  let game: PlayedGame = PlayedGame::start("token");
  let attach: GameAttach = game.read_attach();

  assert_eq!(attach.process, std::process::id());

  // A stranger's first line is no token: turned away, its request never reaching the game.
  let mut stranger: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");

  // Set before writing: macOS refuses a timeout on a socket the game has already closed.
  stranger.set_read_timeout(Some(WAIT)).expect("a timeout");
  writeln!(stranger, "guess\n{{\"id\":\"9\",\"kind\":\"quit\"}}").expect("written");

  let mut closed: String = String::new();
  // Turned away is the connection closed with nothing answered: its end, or a reset where the endpoint let go with
  // the stranger's second line still unread.
  let is_turned_away: bool = match BufReader::new(&stranger).read_line(&mut closed) {
    Ok(read) => read == 0,
    Err(error) => matches!(error.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted),
  };

  assert!(is_turned_away, "answered {closed:?}");

  // A silent connection is let go once its token wait runs out, holding nobody up.
  let silent: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");

  // One bridge leaving quits nothing: the next attaches, and the game hears each leave.
  for _ in 0..2 {
    let mut bridge: GameAttached = GameAttached::connect(attach.clone()).expect("attached");
    let response: GameResponse = bridge
      .channel
      // Past the token wait a silent connection before it may hold the listener for.
      .request(
        GameRequestKind::Read {
          subject: GameReadSubject::Status {},
        },
        WAIT,
      )
      .expect("answered");

    assert!(response.ok && response.result == Some(json!({ "level": "zaton" })));
    bridge.leave();
    assert!(matches!(game.take(), GameEndpointMessage::Request(_)));
    assert_eq!(game.take(), GameEndpointMessage::Left);
  }

  drop(silent);

  let file: PathBuf = game.file.clone();

  game.stop();
  assert!(!file.exists(), "the attach file goes with the endpoint");
}

#[test]
fn a_session_ending_leaves_an_attached_game_running_and_the_game_hears_the_bridge_left() {
  let game: PlayedGame = PlayedGame::start("session");
  let mut server: McpServer = McpServer::new(game.create_bridge());
  let mut answers: Vec<u8> = Vec::new();

  server
    .serve(
      Cursor::new("{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"game_attach\"}}\n"),
      &mut answers,
    )
    .expect("served");

  assert!(
    String::from_utf8_lossy(&answers).contains(&format!("Attached to the game (process {})", std::process::id())),
    "{}",
    String::from_utf8_lossy(&answers)
  );
  // The attach's status read, then the leave as the session's input ended: never a quit.
  assert!(matches!(
    game.take(),
    GameEndpointMessage::Request(GameRequest {
      kind: GameRequestKind::Read { .. },
      ..
    })
  ));
  assert_eq!(game.take(), GameEndpointMessage::Left);
  game.stop();
}

#[test]
fn ids_of_two_bridges_never_meet_so_one_cannot_take_the_others_late_answer() {
  let game: PlayedGame = PlayedGame::start("ids");
  let attach: GameAttach = game.read_attach();
  let first: GameAttached = GameAttached::connect(attach.clone()).expect("attached");
  let first_id: String = first.channel.get_next_id();

  drop(first);
  assert_eq!(game.take(), GameEndpointMessage::Left);

  let second: GameAttached = GameAttached::connect(attach).expect("attached");

  assert_ne!(second.channel.get_next_id(), first_id);
  drop(second);
  game.stop();
}

#[test]
fn checks_the_game_it_attaches_to_by_reading_its_status() {
  let game: PlayedGame = PlayedGame::start("check");
  let mut bridge: GameBridge = game.create_bridge();
  let attached: String = bridge.attach().expect("attached");

  assert!(
    attached.starts_with(&format!("Attached to the game (process {})", std::process::id())),
    "{attached}"
  );
  assert!(matches!(
    game.take(),
    GameEndpointMessage::Request(GameRequest {
      kind: GameRequestKind::Read {
        subject: GameReadSubject::Status {}
      },
      ..
    })
  ));
  bridge.detach().expect("detached");
  assert_eq!(game.take(), GameEndpointMessage::Left);
  game.stop();
}

#[test]
fn tells_a_process_that_runs_from_one_that_exited() {
  let image: String = std::env::current_exe()
    .expect("this executable")
    .file_name()
    .expect("a file name")
    .to_string_lossy()
    .into_owned();
  let exited: ExitedProcess = ExitedProcess::run();

  assert_eq!(GameProcess::new(std::process::id(), &image).is_running(), Some(true));
  assert_eq!(
    GameProcess::new(std::process::id(), "no-such-game.exe").is_running(),
    Some(false),
    "an id now running another program is not the game"
  );
  assert_eq!(GameProcess::new(exited.get_id(), &image).is_running(), Some(false));
}

#[test]
fn says_an_attach_file_a_game_that_no_longer_runs_left_behind_is_left_over_and_keeps_it() {
  let directory: PathBuf = create_directory("attach-stale");
  let file: PathBuf = directory.join(GameAttach::FILE_NAME);
  // A port nothing listens on any more.
  let port: u16 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
    .and_then(|listener| listener.local_addr())
    .expect("a port")
    .port();
  let exited: ExitedProcess = ExitedProcess::run();
  let attach: GameAttach = GameAttach {
    port,
    token: String::from("token"),
    process: exited.get_id(),
    description_digest: GameDescriptionDigest::of(&describe(Vec::new())),
    is_development: true,
  };

  fs::write(&file, serde_json::to_vec(&attach).expect("written")).expect("the attach file");

  let mut bridge: GameBridge = GameBridge::new(
    PathBuf::from("xrf-game.exe"),
    GameLogs::new(Vec::new()),
    vec![file.clone()],
  );
  let refusal: String = bridge.attach().expect_err("nothing to attach to").to_string();

  assert!(
    refusal.starts_with(&format!(
      "The bridge refused: '{}' is left over from a game that no longer runs (process {})",
      file.display(),
      attach.process
    )),
    "{refusal}"
  );
  assert!(file.is_file(), "the file is left in place");

  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn answers_an_exposed_commands_call_with_its_lines_as_text_and_its_typed_answer_as_structured_content() {
  let game: PlayedGame = PlayedGame::start("structured");
  let mut bridge: GameBridge = game.create_bridge();

  bridge.attach().expect("attached");

  let mut server: McpServer = McpServer::new(bridge);
  let call: Value = json!({
    "jsonrpc": "2.0",
    "id": 3,
    "method": "tools/call",
    "params": { "name": "game_pose", "arguments": { "position": [1, 2, 3] } }
  });
  let answered: Value = server.handle_line(&call.to_string()).expect("answered");
  let stood: GameConsoleResult = create_stood();

  // The attach's status read, then the call as a command request carrying the tool's arguments as its values.
  game.take();
  assert!(
    matches!(
      game.take(),
      GameEndpointMessage::Request(GameRequest {
        kind: GameRequestKind::Command { ref name, ref values },
        ..
      }) if name == "camera pose" && *values == json!({ "position": [1, 2, 3] })
    ),
    "the call is camera pose's"
  );
  assert_eq!(answered["result"]["isError"], json!(false), "{answered}");
  assert_eq!(
    answered["result"]["content"][0]["text"],
    json!("Actor stood at x 1.0 y 2.0 z 3.0")
  );
  assert_eq!(
    answered["result"]["structuredContent"],
    stood.value.expect("a typed answer")
  );
  assert_eq!(answered["result"]["structuredContent"]["taken"], json!(4210));

  drop(server);
  game.stop();
}

#[test]
fn tells_the_agent_a_request_the_game_cannot_read_as_the_bridge_and_game_disagreeing_on_the_protocol() {
  let game: PlayedGame = PlayedGame::start("skew");
  let mut bridge: GameBridge = game.create_bridge();

  bridge.attach().expect("attached");

  let mut server: McpServer = McpServer::new(bridge);
  let call: Value = json!({
    "jsonrpc": "2.0",
    "id": 4,
    "method": "tools/call",
    "params": { "name": "game_console", "arguments": { "line": SKEWED } }
  });
  let answered: Value = server.handle_line(&call.to_string()).expect("answered");

  assert_eq!(answered["result"]["isError"], json!(true), "{answered}");
  assert_eq!(
    answered["result"]["content"][0]["text"],
    json!(format!(
      "{}a 'pose' request is not one this game takes: unknown variant `pose`, expected one of `read`, `command`, \
       `describe`, `input`, `console`, `wait`, `capture`, `quit`. {}",
      GameFailure::GAME,
      GameFailure::PROTOCOL_SKEW
    ))
  );
  assert_eq!(
    GameFailure::of_refusal(GameResponse::fail("1", "no frame")).to_string(),
    "The game refused: no frame",
    "any other refusal reads as the game said it"
  );

  drop(server);
  game.stop();
}

#[test]
fn writes_the_digest_of_what_it_offers_and_the_runs_level_into_its_attach_file() {
  let game: PlayedGame = PlayedGame::start_describing("digest", describe(vec![describe_pose()]), false);
  let attach: GameAttach = game.read_attach();

  assert_eq!(
    attach.description_digest,
    GameDescriptionDigest::of(&describe(vec![describe_pose()])),
    "the description's alone, whatever the run's level"
  );
  assert!(!attach.is_development);
  game.stop();
}

/// The tools listed by name.
fn list_names(server: &mut McpServer) -> Vec<String> {
  let listed: Value = server
    .handle_line(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#)
    .expect("listed");

  listed["result"]["tools"]
    .as_array()
    .expect("a list")
    .iter()
    .filter_map(|tool| tool["name"].as_str().map(String::from))
    .collect()
}

/// A release run describing itself as listed is asked for nothing more, but lists anew for its level: the development
/// command's tool left out, and a call to it unknown, as any tool not listed is.
#[test]
fn lists_a_release_run_anew_for_its_level_alone_leaving_its_development_commands_tools_out() {
  let game: PlayedGame = PlayedGame::start_describing("release", describe(vec![describe_pose()]), false);
  let mut server: McpServer = McpServer::new(game.create_bridge());

  assert!(
    list_names(&mut server).contains(&String::from("game_pose")),
    "before any start, everything described"
  );

  let attached: Value = server
    .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"game_attach"}}"#)
    .expect("answered");

  assert_eq!(
    attached["result"]["content"][0]["text"],
    json!(format!(
      "Attached to the game (process {}) in a release run",
      std::process::id()
    ))
  );
  assert_eq!(
    server.take_notification(),
    Some(json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" })),
    "the same digest at another level"
  );
  assert!(!list_names(&mut server).contains(&String::from("game_pose")));

  let called: Value = server
    .handle_line(
      r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"game_pose","arguments":{"position":[1,2,3]}}}"#,
    )
    .expect("answered");

  assert_eq!(called["error"]["code"], json!(-32_602), "{called}");
  assert_eq!(called["error"]["message"], json!("Unknown tool 'game_pose'."));

  drop(server);

  // The attach's status read, nothing asked for its description, then the leave: the call never reached the game.
  assert!(matches!(
    game.take(),
    GameEndpointMessage::Request(GameRequest {
      kind: GameRequestKind::Read { .. },
      ..
    })
  ));
  assert_eq!(game.take(), GameEndpointMessage::Left);
  game.stop();
}

#[test]
fn asks_a_game_describing_itself_otherwise_for_its_description_lists_its_tools_anew_and_tells_the_client() {
  let spin: GameConsoleCommandDescription = GameConsoleCommandDescription {
    name: String::from("camera spin"),
    about: String::from("spins the camera"),
    availability: GameAvailability::Development,
    usage: String::new(),
    input: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
    exposure: Some(String::from("spin")),
    answer: None,
  };
  let game: PlayedGame = PlayedGame::start_describing("relist", describe(vec![describe_pose(), spin]), true);
  let mut server: McpServer = McpServer::new(game.create_bridge());

  assert!(!list_names(&mut server).contains(&String::from("game_spin")));

  let attached: Value = server
    .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"game_attach"}}"#)
    .expect("answered");

  assert_eq!(attached["result"]["isError"], json!(false), "{attached}");
  // The attach's status read, then the description its digest told another of.
  game.take();
  assert!(matches!(
    game.take(),
    GameEndpointMessage::Request(GameRequest {
      kind: GameRequestKind::Describe,
      ..
    })
  ));
  assert_eq!(
    server.take_notification(),
    Some(json!({ "jsonrpc": "2.0", "method": "notifications/tools/list_changed" }))
  );
  assert_eq!(server.take_notification(), None, "told once");
  let names: Vec<String> = list_names(&mut server);

  assert_eq!(names[names.len() - 2..], ["game_pose", "game_spin"]);

  drop(server);
  game.stop();
}

#[test]
fn asks_a_game_describing_itself_as_listed_for_nothing_more() {
  let game: PlayedGame = PlayedGame::start("same");
  let mut server: McpServer = McpServer::new(game.create_bridge());

  let attached: Value = server
    .handle_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"game_attach"}}"#)
    .expect("answered");

  assert_eq!(
    attached["result"]["content"][0]["text"],
    json!(format!(
      "Attached to the game (process {}) in a development run",
      std::process::id()
    ))
  );
  assert!(
    list_names(&mut server).contains(&String::from("game_pose")),
    "a development run offers its development commands' tools"
  );
  server
    .handle_line(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"game_detach"}}"#)
    .expect("answered");

  // The attach's status read and the leave, nothing between.
  assert!(matches!(
    game.take(),
    GameEndpointMessage::Request(GameRequest {
      kind: GameRequestKind::Read { .. },
      ..
    })
  ));
  assert_eq!(game.take(), GameEndpointMessage::Left);
  assert_eq!(server.take_notification(), None);

  drop(server);
  game.stop();
}
