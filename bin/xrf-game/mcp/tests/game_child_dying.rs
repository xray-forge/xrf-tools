//! A game the bridge started that dies while a request is in flight.
//!
//! The game's stand-in is this executable itself, run by the bridge as its child: the bridge hands every game it starts
//! `--mcp`, which no test harness takes, so this target has no harness and plays the game whenever it is handed that.
//! Run as the stand-in it writes a log ending in a panic, says it is ready, and then, for the level `dies`, takes one
//! request and exits without answering it; for any other level it plays on until its input closes.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::{fs, io};

use log::{Level, Record};
use xrf_game_mcp::{GameBridge, GameEvent, GameLaunch, GameLogs, GameRequestKind};
use xrf_logging::{LogLayout, LogPanic, LogTimestamp};

/// The level a stand-in dies on once a request comes.
const DIES: &str = "dies";

/// The level a stand-in plays on until it is quit.
const LIVES: &str = "lives";

/// The exit code a dying stand-in exits with.
const EXIT_CODE: i32 = 3;

fn main() {
  let arguments: Vec<String> = std::env::args().collect();

  if arguments.iter().any(|argument| argument == "--mcp") {
    play_stand_in(&arguments);
  } else {
    a_started_game_dying_mid_request_is_said_gone_by_its_exit_code_and_a_new_start_is_taken();
  }
}

/// The value of the option `name` in `arguments`, as the bridge writes it (`--name=value`).
fn read_option<'a>(arguments: &'a [String], name: &str) -> &'a str {
  let prefix: String = format!("--{name}=");

  arguments
    .iter()
    .find_map(|argument| argument.strip_prefix(&prefix))
    .unwrap_or_else(|| panic!("the bridge passes --{name}"))
}

/// Plays the game for the bridge: its log, in the folder `--root` names, ends in a panic and an error, as a game that
/// died writes it; it says the level `--level` names is ready, then dies at the first request or plays on.
fn play_stand_in(arguments: &[String]) {
  let logs: &Path = Path::new(read_option(arguments, "root"));
  let level: &str = read_option(arguments, "level");

  write_log(logs, std::process::id());

  let mut output: io::Stdout = io::stdout();
  let ready: String = serde_json::to_string(&GameEvent::Ready {
    level: level.to_owned(),
  })
  .expect("written");

  writeln!(output, "{ready}")
    .and_then(|()| output.flush())
    .expect("said ready");

  let mut lines = io::stdin().lock().lines();

  if level == DIES {
    lines.next().expect("a request").expect("read");
    std::process::exit(EXIT_CODE);
  }

  // Played on until the bridge closes the input, which is how it quits its game.
  for line in lines {
    line.expect("read");
  }
}

/// Writes the log of the game `process` in `logs`, ending in a panic and an error after it.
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
  let panic: String = format!("{}'main' at src\\console.rs:5:3: the reason", LogPanic::PREFIX);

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

/// A game started by `game_start` that takes a request and exits without answering it is said gone while answering
/// the request, by its exit code, with its own log's panic and last error; it is let go, so a request after it is told
/// no game runs and the next start is taken.
fn a_started_game_dying_mid_request_is_said_gone_by_its_exit_code_and_a_new_start_is_taken() {
  let logs: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-child-dying-{}", std::process::id()));
  let root: String = logs.to_string_lossy().into_owned();

  let _ = fs::remove_dir_all(&logs);
  fs::create_dir_all(&logs).expect("the folder");

  let mut bridge: GameBridge = GameBridge::new(
    std::env::current_exe().expect("this executable"),
    GameLogs::new(vec![logs.clone()]),
    Vec::new(),
  );

  assert_eq!(
    bridge.start(&GameLaunch::new(&root, DIES)).expect("ready"),
    format!("The game shows '{DIES}'")
  );

  let gone: String = bridge
    .ask(GameRequestKind::Console {
      line: String::from("status"),
    })
    .expect_err("the game dies")
    .to_string();

  assert!(
    gone.contains(&format!(
      "The game exited with exit code {EXIT_CODE} while answering the request."
    )),
    "{gone}"
  );
  assert!(gone.contains("'main' at src\\console.rs:5:3: the reason"), "{gone}");
  assert!(gone.ends_with("] The game cannot run: it panicked"), "{gone}");
  assert!(
    bridge
      .ask(GameRequestKind::Console {
        line: String::from("status"),
      })
      .expect_err("let go")
      .to_string()
      .contains("no game runs"),
    "the dead game is let go"
  );

  assert_eq!(
    bridge.start(&GameLaunch::new(&root, LIVES)).expect("a new start"),
    format!("The game shows '{LIVES}'")
  );
  assert_eq!(bridge.quit().expect("quit"), "The game exited with exit code 0");

  let _ = fs::remove_dir_all(&logs);
}
