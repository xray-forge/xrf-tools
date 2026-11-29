use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

use log::{Level, Record};
use serde_json::json;
use xrf_logging::{LogLayout, LogPanic, LogTimestamp};

use crate::bridge::game_bridge::GameBridge;
use crate::bridge::game_exit::GameExit;
use crate::bridge::game_launch::GameLaunch;
use crate::bridge::game_logs::GameLogs;
use crate::wire::game_attach::GameAttach;
use crate::wire::game_request::GameRequest;
use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_response::GameResponse;

fn directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-gone-{name}-{}", std::process::id()));

  let _ = fs::remove_dir_all(&directory);
  fs::create_dir_all(&directory).expect("the directory is made");

  directory
}

/// Writes a game log for `process` in `logs` ending in a panic and an error after it.
fn write_log(logs: &Path, process: u32) {
  let line = |level: Level, target: &str, text: &str| {
    LogLayout::format_line(
      &Record::builder()
        .level(level)
        .target(target)
        .args(format_args!("{text}"))
        .build(),
      &LogTimestamp::of_unix_millis(1_795_910_400_000),
    )
  };
  let panic: String = format!(
    "{}'main' at src\\console.rs:5:3: the reason\nBacktrace (3 frames of the panic's handling and 2 of the thread's \
     start left out):\n   3: xrf_game::console\n             at src\\console.rs:5",
    LogPanic::PREFIX
  );

  fs::write(
    logs.join(format!("xrf-game.2026-11-29T00-00-00Z.{process}.log")),
    [
      line(Level::Info, "xrf_game", "the game starts"),
      line(Level::Error, "xrf_logging::log_setup", &panic),
      line(Level::Error, "xrf_game", "The game cannot run: it panicked"),
    ]
    .concat(),
  )
  .expect("written");
}

/// Plays a game that attached bridges reach: takes the token, answers the first request, then closes the connection as
/// a game that died does once the second request comes.
fn play_dying_game(listener: TcpListener) {
  let (stream, _) = listener.accept().expect("a bridge connects");
  let mut lines = BufReader::new(stream.try_clone().expect("a copy")).lines();
  let mut writer: TcpStream = stream.try_clone().expect("a copy");

  lines.next().expect("the token").expect("read");

  let request: GameRequest = serde_json::from_str(&lines.next().expect("a request").expect("read")).expect("parsed");
  let answer: String =
    serde_json::to_string(&GameResponse::succeed(&request.id, json!({ "level": "zaton" }))).expect("written");

  writeln!(writer, "{answer}")
    .and_then(|()| writer.flush())
    .expect("answered");
  lines.next().expect("a second request").expect("read");
  stream.shutdown(Shutdown::Both).expect("closed");
}

#[test]
fn an_attached_game_whose_connection_closes_mid_request_is_said_gone_with_its_logs_panic_and_last_error() {
  let root: PathBuf = directory("attached");
  let logs: PathBuf = root.join("logs");
  let file: PathBuf = root.join(GameAttach::FILE_NAME);
  let listener: TcpListener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("listening");
  let attach: GameAttach = GameAttach {
    port: listener.local_addr().expect("an address").port(),
    token: String::from("token"),
    // The bridge asks whether this process runs the game by its image: this test executable stands in for it.
    process: std::process::id(),
    level: String::from("zaton"),
  };

  fs::create_dir_all(&logs).expect("the folder");
  fs::write(&file, serde_json::to_vec(&attach).expect("written")).expect("the attach file");
  write_log(&logs, std::process::id());

  let game = thread::spawn(move || play_dying_game(listener));
  let mut bridge: GameBridge = GameBridge::new(
    std::env::current_exe().expect("this executable"),
    GameLogs::new(vec![logs]),
    vec![file],
  );

  bridge.attach().expect("attached");

  let gone: String = bridge
    .ask(GameRequestKind::Console {
      line: String::from("status"),
    })
    .expect_err("the game is gone")
    .to_string();

  game.join().expect("played");
  assert!(
    gone.contains("The attached game is gone while answering the request: its connection closed."),
    "{gone}"
  );
  assert!(gone.contains("ends with these errors:\n["), "{gone}");
  assert!(
    gone.contains("'main' at src\\console.rs:5:3: the reason\n    Backtrace ("),
    "{gone}"
  );
  assert!(gone.ends_with("] The game cannot run: it panicked"), "{gone}");
  assert!(
    bridge
      .ask(GameRequestKind::Capture)
      .expect_err("let go")
      .to_string()
      .contains("no game runs"),
    "the gone game is let go"
  );

  let _ = fs::remove_dir_all(&root);
}

#[test]
fn a_game_that_exits_before_it_is_ready_is_said_to_by_its_exit_code_and_a_new_start_is_taken() {
  let logs: PathBuf = directory("child");

  write_log(&logs, 1);

  // This test executable refuses the game's arguments and exits at once, as a game that cannot start does.
  let mut bridge: GameBridge = GameBridge::new(
    std::env::current_exe().expect("this executable"),
    GameLogs::new(vec![logs.clone()]),
    Vec::new(),
  );

  for _ in 0..2 {
    let gone: String = bridge
      .start(&GameLaunch::new("no-root", "no-level"))
      .expect_err("it exits")
      .to_string();

    assert!(gone.contains("The game exited with exit code "), "{gone}");
    assert!(gone.contains(" before it showed the level."), "{gone}");
    assert!(
      gone.contains("the reason"),
      "the newest log is read where none is the process's own: {gone}"
    );
  }

  let _ = fs::remove_dir_all(&logs);
}

#[test]
fn names_an_abort_by_the_status_windows_gives_it() {
  assert_eq!(
    GameExit {
      code: Some(-1_073_740_791)
    }
    .to_string(),
    "exit code 0xC0000409"
  );
  assert_eq!(GameExit { code: Some(101) }.to_string(), "exit code 101");
}
