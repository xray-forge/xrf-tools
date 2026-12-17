//! Bridge-started game dying while a request is in flight, or refusing its start. This executable is the game
//! stand-in: the bridge passes `--mcp` or the verb `verify`, so the target has no harness. Started to verify, or from
//! spawn `refuses`, it says why on standard error and exits as a game refusing its command line does. Otherwise it logs
//! a panic, reports ready on a level named as its spawn, then started from spawn `dies` exits at the first request,
//! else runs until input closes.

use std::io;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use log::{Level, Record};
use xrf_game_mcp::{GameBridge, GameFailure, GameLogs};
use xrf_game_wire::{
  GameConsoleDescription, GameDescription, GameDescriptionDigest, GameEvent, GameLaunch, GameLaunchDescription,
  GameRequestKind,
};
use xrf_logging::{LogLayout, LogPanic, LogTimestamp};

/// Spawn from which the stand-in dies at a request.
const DIES: &str = "dies";

/// Spawn from which the stand-in runs until quit.
const LIVES: &str = "lives";

/// Spawn from which the stand-in refuses its start.
const REFUSES: &str = "refuses";

/// Exit code of a dying stand-in.
const EXIT_CODE: i32 = 3;

/// What a refusing stand-in says on standard error, as the game writes a refused command line.
const REFUSAL: &str = "error: unexpected argument '--preset' found\n\nUsage: xrf-game verify [OPTIONS] <FILE>\n";

fn main() {
  let arguments: Vec<String> = std::env::args().collect();

  if arguments.get(1).is_some_and(|verb| verb == "verify") {
    refuse_start();
  } else if arguments.iter().any(|argument| argument == "--mcp") {
    play_stand_in(&arguments);
  } else {
    a_started_game_dying_mid_request_is_said_gone_by_its_exit_code_and_a_new_start_is_taken();
    a_start_the_game_refuses_is_answered_with_what_it_said_on_standard_error();
  }
}

/// Says why the start is refused on standard error and exits as the game does.
fn refuse_start() -> ! {
  let mut errors: io::Stderr = io::stderr();

  write!(errors, "{REFUSAL}")
    .and_then(|()| errors.flush())
    .expect("said why");
  std::process::exit(i32::from(GameLaunch::USAGE_EXIT_CODE));
}

/// Returns option `name` from `arguments` as the bridge writes it (`--name=value`).
fn read_option<'a>(arguments: &'a [String], name: &str) -> &'a str {
  let prefix: String = format!("--{name}=");

  arguments
    .iter()
    .find_map(|argument| argument.strip_prefix(&prefix))
    .unwrap_or_else(|| panic!("the bridge passes --{name}"))
}

/// Returns the value the bridge writes after `--` in `arguments`, the spawn of a `start`.
fn read_value(arguments: &[String]) -> &str {
  arguments
    .iter()
    .skip_while(|argument| *argument != "--")
    .nth(1)
    .expect("the bridge passes the spawn after --")
}

/// Plays the stand-in: writes a log ending in a panic and an error under `--root`, reports the `start` spawn's level
/// ready, then dies at the first request or runs on.
fn play_stand_in(arguments: &[String]) {
  let logs: &Path = Path::new(read_option(arguments, "root"));
  let spawn: &str = read_value(arguments);

  if spawn == REFUSES {
    refuse_start();
  }

  write_log(logs, std::process::id());

  let mut output: io::Stdout = io::stdout();
  // Ready telling the digest of the description the bridge lists, so it asks for none, at the level it was asked for.
  let ready: String = serde_json::to_string(&GameEvent::Ready {
    level: Some(spawn.to_owned()),
    description_digest: GameDescriptionDigest::of(&describe_nothing()),
    is_development: !arguments.iter().any(|argument| argument == "--no-development"),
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

/// The description the stand-in and its bridge share: no option, command or read.
fn describe_nothing() -> GameDescription {
  GameDescription::new(
    GameLaunchDescription {
      options: Vec::new(),
      verbs: Vec::new(),
    },
    GameConsoleDescription { commands: Vec::new() },
    Vec::new(),
  )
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

  xrf_fs::write(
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

  let _ = xrf_fs::remove_dir_all(&logs);
  xrf_fs::create_dir_all(&logs).expect("the directory");

  let mut bridge: GameBridge = GameBridge::new(
    std::env::current_exe().expect("this executable"),
    GameLogs::new(vec![logs.clone()]),
    Vec::new(),
  )
  .with_description(Some(describe_nothing()));

  assert_eq!(
    bridge.start(&GameLaunch::new(&root, DIES)).expect("ready"),
    format!("The game shows '{DIES}' in a development run")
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

  // Asked for a release run, the game tells it on `ready`, and the answer names it.
  assert_eq!(
    bridge
      .start(&GameLaunch {
        development: Some(false),
        ..GameLaunch::new(&root, LIVES)
      })
      .expect("a new start"),
    format!("The game shows '{LIVES}' in a release run")
  );
  assert!(!bridge.is_development(), "the bridge lists for the run it drives");
  assert_eq!(bridge.quit().expect("quit"), "The game exited with exit code 0");

  let _ = xrf_fs::remove_dir_all(&logs);
}

/// A started or verified game exiting as one refusing its command line is answered with the end of its standard error,
/// in the words the game said it.
fn a_start_the_game_refuses_is_answered_with_what_it_said_on_standard_error() {
  let mut bridge: GameBridge = GameBridge::new(
    std::env::current_exe().expect("this executable"),
    GameLogs::new(Vec::new()),
    Vec::new(),
  );
  let refusal: String = format!("{}{}", GameFailure::START, REFUSAL.trim());

  assert_eq!(
    bridge
      .start(&GameLaunch::new("r", REFUSES))
      .expect_err("refused")
      .to_string(),
    refusal
  );
  assert_eq!(
    bridge
      .verify_replay(
        &GameLaunch {
          root: String::from("r"),
          replay: Some(String::from("a.jsonl")),
          preset: Some(String::from("high")),
          is_headless: true,
          ..GameLaunch::default()
        },
        Duration::from_secs(30),
      )
      .expect_err("refused")
      .to_string(),
    refusal
  );
}
