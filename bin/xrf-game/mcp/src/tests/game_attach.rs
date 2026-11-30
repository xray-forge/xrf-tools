use std::io::{BufRead, BufReader, Cursor, ErrorKind, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::task::Waker;
use std::time::{Duration, Instant};
use std::{fs, thread};

use serde_json::json;

use crate::bridge::game_attached::GameAttached;
use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_process::GameProcess;
use crate::bridge::log::game_logs::GameLogs;
use crate::endpoint::game_endpoint::GameEndpoint;
use crate::endpoint::game_endpoint_message::GameEndpointMessage;
use crate::server::mcp_server::McpServer;
use crate::tests::fixtures::{ExitedProcess, create_directory};
use crate::wire::game_attach::GameAttach;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_request::GameRequest;
use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_response::GameResponse;

/// Longer than any of these exchanges should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(20);

/// Plays the game behind `endpoint` until `until`: answers each request as the game would, a status read with its
/// level, and hands every message it took to `taken`, in order, stopping once `stop` says so. The endpoint is dropped
/// after, as the game exiting drops it.
fn play(endpoint: GameEndpoint, taken: &Sender<GameEndpointMessage>, stop: &Receiver<()>, until: Instant) {
  while Instant::now() < until && stop.try_recv().is_err() {
    match endpoint.take_message() {
      Some(message) => {
        if let GameEndpointMessage::Request(GameRequest { id, kind }) = &message {
          endpoint.answer(&match kind {
            GameRequestKind::Read {
              subject: GameReadSubject::Status,
            } => GameResponse::succeed(id, json!({ "level": "zaton" })),
            _ => GameResponse::fail(id, String::from("not in this test")),
          });
        }

        let _ = taken.send(message);
      }
      None => thread::sleep(Duration::from_millis(5)),
    }
  }
}

/// A game listening in a folder of its own named `name`, played on a thread: its attach file, what it took, and what
/// stops it.
struct PlayedGame {
  /// The attach file it wrote.
  file: PathBuf,
  /// Every message the game took, in order.
  taken: Receiver<GameEndpointMessage>,
  /// Stops the game.
  stop: Sender<()>,
  /// The game's thread.
  thread: thread::JoinHandle<()>,
  /// The folder it listens in.
  directory: PathBuf,
}

impl PlayedGame {
  /// Starts a game listening in a folder named for `name`.
  fn start(name: &str) -> Self {
    let directory: PathBuf = create_directory(&format!("attach-{name}"));
    let endpoint: GameEndpoint = GameEndpoint::listen(&directory, "zaton", Waker::noop().clone()).expect("listening");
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

  /// How to attach to it, as its attach file says.
  fn read_attach(&self) -> GameAttach {
    serde_json::from_slice(&fs::read(&self.file).expect("the attach file")).expect("read")
  }

  /// A bridge whose attach file is this game's; this test executable stands in for the game's image.
  fn create_bridge(&self) -> GameBridge {
    GameBridge::new(
      std::env::current_exe().expect("this executable"),
      GameLogs::new(Vec::new()),
      vec![self.file.clone()],
    )
  }

  /// The next message the game took, waited for until [`WAIT`].
  fn take(&self) -> GameEndpointMessage {
    self.taken.recv_timeout(WAIT).expect("the game took a message")
  }

  /// Stops the game and lets its folder go.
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

  assert_eq!(attach.level, "zaton");
  assert_eq!(attach.process, std::process::id());

  // A stranger's first line is no token: turned away, its request never reaching the game.
  let mut stranger: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");

  writeln!(stranger, "guess\n{{\"id\":\"9\",\"kind\":\"quit\"}}").expect("written");
  stranger.set_read_timeout(Some(WAIT)).expect("a timeout");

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
          subject: GameReadSubject::Status,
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
    String::from_utf8_lossy(&answers).contains("Attached to the game showing 'zaton'"),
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
    attached.starts_with("Attached to the game showing 'zaton'"),
    "{attached}"
  );
  assert!(matches!(
    game.take(),
    GameEndpointMessage::Request(GameRequest {
      kind: GameRequestKind::Read {
        subject: GameReadSubject::Status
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
    level: String::from("zaton"),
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
