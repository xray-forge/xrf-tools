//! Bridge-started game that dies during a request or refuses its start; this executable without a harness plays the
//! game.

use std::io;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use log::{Level, Record};
use xrf_game_mcp::{GameBridge, GameFailure, GameLogs};
use xrf_game_wire::{
  GameConsoleDescription, GameDescription, GameDescriptionDigest, GameEvent, GameLaunch, GameLaunchDescription,
  GameRequestKind, GameScriptDescription,
};
use xrf_logging::{LogLayout, LogPanic, LogTimestamp};

const DIES: &str = "dies";

const LIVES: &str = "lives";

const REFUSES: &str = "refuses";

const EXIT_CODE: i32 = 3;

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

fn refuse_start() -> ! {
  let mut errors: io::Stderr = io::stderr();

  write!(errors, "{REFUSAL}")
    .and_then(|()| errors.flush())
    .expect("said why");
  std::process::exit(i32::from(GameLaunch::USAGE_EXIT_CODE));
}

fn read_option<'a>(arguments: &'a [String], name: &str) -> &'a str {
  let prefix: String = format!("--{name}=");

  arguments
    .iter()
    .find_map(|argument| argument.strip_prefix(&prefix))
    .unwrap_or_else(|| panic!("the bridge passes --{name}"))
}

fn read_value(arguments: &[String]) -> &str {
  arguments
    .iter()
    .skip_while(|argument| *argument != "--")
    .nth(1)
    .expect("the bridge passes the spawn after --")
}

fn play_stand_in(arguments: &[String]) {
  let logs: &Path = Path::new(read_option(arguments, "root"));
  let spawn: &str = read_value(arguments);

  if spawn == REFUSES {
    refuse_start();
  }

  write_log(logs, std::process::id());

  let mut output: io::Stdout = io::stdout();
  // The bridge already lists this description, so it requests none.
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

  for line in lines {
    line.expect("read");
  }
}

fn describe_nothing() -> GameDescription {
  GameDescription::new(
    GameLaunchDescription {
      options: Vec::new(),
      verbs: Vec::new(),
    },
    GameConsoleDescription { commands: Vec::new() },
    Vec::new(),
    GameScriptDescription::default(),
  )
}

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
