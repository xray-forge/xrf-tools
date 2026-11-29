use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::task::Waker;
use std::time::{Duration, Instant};
use std::{fs, thread};

use serde_json::json;

use crate::bridge::game_attached::GameAttached;
use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_logs::GameLogs;
use crate::bridge::game_process::GameProcess;
use crate::endpoint::game_endpoint::GameEndpoint;
use crate::wire::game_attach::GameAttach;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_request::GameRequest;
use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_response::GameResponse;

/// An empty folder of its own under the system's temporary one.
fn create_directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-attach-{name}-{}", std::process::id()));

  let _ = fs::remove_dir_all(&directory);

  directory
}

/// Answers `endpoint`'s first `count` requests as the game would, a status read with its level, waiting for them until
/// `until`; the endpoint dropped after, as the game exiting drops it.
fn serve(endpoint: GameEndpoint, mut count: usize, until: Instant) {
  while count > 0 && Instant::now() < until {
    if let Some(GameRequest { id, kind }) = endpoint.take_request() {
      let response: GameResponse = match kind {
        GameRequestKind::Read {
          subject: GameReadSubject::Status,
        } => GameResponse::succeed(&id, json!({ "level": "zaton" })),
        _ => GameResponse::fail(&id, String::from("not in this test")),
      };

      endpoint.answer(&response);
      count -= 1;
    }

    thread::sleep(Duration::from_millis(5));
  }
}

/// Attaches as `attach` says, reads the status and leaves, answering whether the game answered.
fn attach_once(attach: GameAttach) -> bool {
  let mut bridge: GameAttached = GameAttached::connect(attach).expect("attached");
  let response: GameResponse = bridge
    .channel
    // Past the token wait a silent connection before it may hold the listener for.
    .request(
      GameRequestKind::Read {
        subject: GameReadSubject::Status,
      },
      Duration::from_secs(10),
    )
    .expect("answered");

  bridge.leave();

  response.ok && response.result == Some(json!({ "level": "zaton" }))
}

#[test]
fn a_bridge_attaches_by_the_token_written_beside_the_game_and_a_stranger_does_not() {
  let directory: PathBuf = create_directory("token");
  let endpoint: GameEndpoint = GameEndpoint::listen(&directory, "zaton", Waker::noop().clone()).expect("listening");
  let file: PathBuf = directory.join(GameAttach::FILE_NAME);
  let attach: GameAttach = serde_json::from_slice(&fs::read(&file).expect("the attach file")).expect("read");

  assert_eq!(attach.level, "zaton");
  assert_eq!(attach.process, std::process::id());

  // A stranger's first line is no token: turned away, its request never reaching the game.
  let mut stranger: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");

  writeln!(stranger, "guess\n{{\"id\":\"9\",\"kind\":\"quit\"}}").expect("written");

  let mut closed: String = String::new();

  stranger
    .set_read_timeout(Some(Duration::from_secs(5)))
    .expect("a timeout");

  // Turned away is the connection closed with nothing answered: its end, or a reset where the endpoint let go with
  // the stranger's second line still unread.
  let is_turned_away: bool = match BufReader::new(&stranger).read_line(&mut closed) {
    Ok(read) => read == 0,
    Err(error) => matches!(error.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted),
  };

  assert!(is_turned_away, "answered {closed:?}");
  assert!(endpoint.take_request().is_none());

  // A silent connection is let go once its token wait runs out, holding nobody up.
  let silent: TcpStream = TcpStream::connect((Ipv4Addr::LOCALHOST, attach.port)).expect("connected");
  let server = thread::spawn(move || serve(endpoint, 2, Instant::now() + Duration::from_secs(20)));

  // One bridge leaving quits nothing: the next attaches.
  assert!(attach_once(attach.clone()));
  assert!(attach_once(attach));
  server.join().expect("served");
  drop(silent);

  assert!(!file.exists(), "the attach file goes with the endpoint");

  let _ = fs::remove_dir_all(&directory);
}

#[test]
fn checks_the_game_it_attaches_to_by_reading_its_status() {
  let directory: PathBuf = create_directory("check");
  let endpoint: GameEndpoint = GameEndpoint::listen(&directory, "zaton", Waker::noop().clone()).expect("listening");
  let file: PathBuf = directory.join(GameAttach::FILE_NAME);
  let (asked, kinds) = mpsc::channel::<GameRequestKind>();
  // The endpoint is handed back once it answered the first request, kept until the bridge has left.
  let server = thread::spawn(move || {
    let until: Instant = Instant::now() + Duration::from_secs(20);

    while Instant::now() < until {
      if let Some(GameRequest { id, kind }) = endpoint.take_request() {
        endpoint.answer(&GameResponse::succeed(&id, json!({ "level": "zaton" })));
        let _ = asked.send(kind);

        break;
      }

      thread::sleep(Duration::from_millis(5));
    }

    endpoint
  });
  // The bridge asks whether the file's process runs the game by its image: this test executable stands in for it.
  let mut bridge: GameBridge = GameBridge::new(
    std::env::current_exe().expect("this executable"),
    GameLogs::new(Vec::new()),
    vec![file],
  );
  let attached: String = bridge.attach().expect("attached");

  assert!(
    attached.starts_with("Attached to the game showing 'zaton'"),
    "{attached}"
  );
  assert_eq!(
    kinds.recv_timeout(Duration::from_secs(20)).ok(),
    Some(GameRequestKind::Read {
      subject: GameReadSubject::Status,
    })
  );
  bridge.detach().expect("detached");
  drop(server.join().expect("served"));

  let _ = fs::remove_dir_all(&directory);
}

/// The id of a process that ran and exited: this test executable listing its tests.
fn find_exited_process() -> u32 {
  let mut child: Child = Command::new(std::env::current_exe().expect("this executable"))
    .arg("--list")
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .spawn()
    .expect("started");
  let id: u32 = child.id();

  child.wait().expect("exited");

  id
}

#[test]
fn tells_a_process_that_runs_from_one_that_exited() {
  let image: String = std::env::current_exe()
    .expect("this executable")
    .file_name()
    .expect("a file name")
    .to_string_lossy()
    .into_owned();

  assert_eq!(GameProcess::new(std::process::id(), &image).is_running(), Some(true));
  assert_eq!(
    GameProcess::new(std::process::id(), "no-such-game.exe").is_running(),
    Some(false),
    "an id now running another program is not the game"
  );
  assert_eq!(
    GameProcess::new(find_exited_process(), &image).is_running(),
    Some(false)
  );
}

#[test]
fn says_an_attach_file_a_game_that_no_longer_runs_left_behind_is_left_over_and_keeps_it() {
  let directory: PathBuf = create_directory("stale");
  let file: PathBuf = directory.join(GameAttach::FILE_NAME);
  // A port nothing listens on any more.
  let port: u16 = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
    .and_then(|listener| listener.local_addr())
    .expect("a port")
    .port();
  let attach: GameAttach = GameAttach {
    port,
    token: String::from("token"),
    process: find_exited_process(),
    level: String::from("zaton"),
  };

  fs::create_dir_all(&directory).expect("the folder");
  fs::write(&file, serde_json::to_vec(&attach).expect("written")).expect("the attach file");

  let mut bridge: GameBridge = GameBridge::new(
    PathBuf::from("xrf-game.exe"),
    GameLogs::new(Vec::new()),
    vec![file.clone()],
  );
  let refusal: String = bridge.attach().expect_err("nothing to attach to").to_string();

  assert!(
    refusal.contains(&format!(
      "'{}' is left over from a game that no longer runs (process {})",
      file.display(),
      attach.process
    )),
    "{refusal}"
  );
  assert!(file.is_file(), "the file is left in place");

  let _ = fs::remove_dir_all(&directory);
}
