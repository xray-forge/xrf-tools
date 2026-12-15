//! Bridge-started game dying while a request is in flight. This executable is the game stand-in: the bridge passes
//! `--mcp`, so the target has no harness. It logs a panic, reports ready on a level named as its spawn, then started
//! from spawn `dies` exits at the first request, else runs until input closes.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::{fs, io};

use log::{Level, Record};
use xrf_game_mcp::{GameBridge, GameLogs};
use xrf_game_wire::{GameEvent, GameLaunch, GameRequestKind};
use xrf_logging::{LogLayout, LogPanic, LogTimestamp};

/// Spawn from which the stand-in dies at a request.
const DIES: &str = "dies";

/// Spawn from which the stand-in runs until quit.
const LIVES: &str = "lives";

/// Exit code of a dying stand-in.
const EXIT_CODE: i32 = 3;

fn main() {
  let arguments: Vec<String> = std::env::args().collect();

  if arguments.iter().any(|argument| argument == "--mcp") {
    play_stand_in(&arguments);
  } else {
    a_started_game_dying_mid_request_is_said_gone_by_its_exit_code_and_a_new_start_is_taken();
  }
}

/// Returns option `name` from `arguments` as the bridge writes it (`--name=value`).
fn read_option<'a>(arguments: &'a [String], name: &str) -> &'a str {
  let prefix: String = format!("--{name}=");

  arguments
    .iter()
    .find_map(|argument| argument.strip_prefix(&prefix))
    .unwrap_or_else(|| panic!("the bridge passes --{name}"))
}

/// Plays the stand-in: writes a log ending in a panic and an error under `--root`, reports the `--start` spawn's
/// level ready, then dies at the first request or runs on.
fn play_stand_in(arguments: &[String]) {
  let logs: &Path = Path::new(read_option(arguments, "root"));
  let spawn: &str = read_option(arguments, "start");

  write_log(logs, std::process::id());

  let mut output: io::Stdout = io::stdout();
  // Ready as a game older than its description says it, telling no digest, so the bridge asks for none.
  let ready: String = serde_json::to_string(&GameEvent::Ready {
    level: Some(spawn.to_owned()),
    description_digest: None,
  })
  .expect("written");

  writeln!(output, "{ready}")
    .and_then(|()| output.flush())
    .expect("said ready");

  let mut lines = io::stdin().lock().lines();

  if spawn == DIES {
    lines.next().expect("a request").expect("read");
    std::process::exit(EXIT_CODE);
  }

  // Played on until the bridge closes the input, which is how it quits its game.
  for line in lines {
    line.expect("read");
  }
}

/// Writes game `process`'s log in `logs`, ending in a panic and a later error.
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

/// Started game exiting mid-request is reported gone with its exit code, panic and last error; later requests see no
/// game and a new start is taken.
fn a_started_game_dying_mid_request_is_said_gone_by_its_exit_code_and_a_new_start_is_taken() {
  let logs: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-child-dying-{}", std::process::id()));
  let root: String = logs.to_string_lossy().into_owned();

  let _ = fs::remove_dir_all(&logs);
  fs::create_dir_all(&logs).expect("the directory");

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
