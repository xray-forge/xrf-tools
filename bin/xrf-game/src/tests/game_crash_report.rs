//! Text of a crash report, for its file and for the dialog.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use xrf_crash::CrashMonitorHandler;
use xrf_error::XrfError;
use xrf_game_presentation::GameRunContext;
use xrf_game_presentation::fixtures::fixture_run::create_run_info;
use xrf_logging::LogTimestamp;

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_monitor::GameCrashMonitor;
use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;
use crate::tests::fixtures::temporary_directory;

fn panic_of(lines: usize) -> String {
  let mut text: String = String::from("Panicked on thread 'main' at src\\run\\game_play.rs:12:9: lost the level");

  for index in 1..lines {
    text.push_str(&format!("\n  {index}: frame {index}"));
  }

  text
}

fn report(cause: GameCrashCause, panic: Option<String>, log_file: Option<PathBuf>) -> GameCrashReport {
  GameCrashReport {
    cause,
    panic,
    run: GameRunContext::new(create_run_info()).create_report().to_string(),
    process: 4242,
    // 2026-12-07T19:23:25.250Z.
    time: LogTimestamp::of_system_time(UNIX_EPOCH + Duration::from_millis(1_796_671_405_250)),
    log_file,
  }
}

#[test]
fn tells_a_panic_by_its_first_lines_and_points_at_the_reports_directory() {
  let text: String = report(
    GameCrashCause::Panic,
    Some(panic_of(GameCrashReport::PANIC_LINES + 4)),
    None,
  )
  .format_summary(Some(Path::new("crashes").join("2026-12-07T19-23-25Z.4242").as_path()));

  assert!(text.starts_with("The game stopped on a panic.\n\nPanicked on thread 'main' at src\\run\\game_play.rs:12:9"));
  assert!(text.contains(&format!("frame {}", GameCrashReport::PANIC_LINES - 1)));
  assert!(!text.contains(&format!("frame {}", GameCrashReport::PANIC_LINES)));
  assert!(text.contains("... 4 more lines"));
  assert!(text.ends_with(&format!(
    "The crash report, with a copy of the log, is in:\n{}",
    Path::new("crashes").join("2026-12-07T19-23-25Z.4242").display()
  )));
}

#[test]
fn points_at_the_log_where_no_report_was_saved_and_says_when_no_log_was_written() {
  let log: PathBuf = PathBuf::from("logs").join("xrf-game.log");

  assert_eq!(
    report(
      GameCrashCause::Error(String::from("the game's loop faulted at tick 266")),
      Some(panic_of(3)),
      Some(log.clone())
    )
    .format_summary(None),
    format!(
      "The game stopped: the game's loop faulted at tick 266\n\n\
       Panicked on thread 'main' at src\\run\\game_play.rs:12:9: lost the level\n  1: frame 1\n  2: frame 2\n\n\
       The log holds the full report:\n{}",
      log.display()
    )
  );
  assert_eq!(
    report(
      GameCrashCause::Error(String::from("the tree holds no spawns\\all.spawn")),
      None,
      None
    )
    .format_summary(None),
    "The game stopped: the tree holds no spawns\\all.spawn\n\nNo log file was written."
  );
}

#[test]
fn keeps_the_reason_the_runs_context_and_the_whole_panic_in_the_reports_file() {
  let text: String = report(
    GameCrashCause::Panic,
    Some(panic_of(GameCrashReport::PANIC_LINES + 4)),
    None,
  )
  .to_string();

  assert!(
    text.starts_with(
      "XRF game crash report\n\nTime: 2026-12-07T19:23:25.250Z\nThe game stopped on a panic.\n\nBuild\n  Version: 0.1.0"
    ),
    "{text}"
  );
  assert!(text.contains("\n  Command line: \"C:\\Games\\X R F\\xrf-game.exe\" --seed 7\n"));
  assert!(text.contains("\n\nPanicked on thread 'main'"));
  assert!(text.ends_with(&format!("frame {}\n", GameCrashReport::PANIC_LINES + 3)));
}

#[test]
fn saves_a_report_in_a_directory_of_its_own_with_its_logs_and_settings_copies() {
  let directory: PathBuf = temporary_directory("crash-report");
  let log: PathBuf = directory.join("run.log");
  let settings: PathBuf = directory.join("settings.ltx");

  xrf_fs::create_dir_all(&directory).expect("the test directory is made");
  xrf_fs::write(&log, "the run's log").expect("the log is written");
  xrf_fs::write(&settings, "[window]").expect("the settings are written");

  let saved: PathBuf = GameCrashReports::new(directory.join("crashes"))
    .write(
      &report(GameCrashCause::Panic, Some(panic_of(2)), Some(log)),
      Some(&settings),
    )
    .expect("the report is saved");

  assert_eq!(saved, directory.join("crashes").join("2026-12-07T19-23-25Z.4242"));
  assert!(
    xrf_fs::read_to_string(saved.join(GameCrashReports::REPORT_FILE))
      .expect("the report is read")
      .contains("frame 1")
  );
  assert_eq!(
    xrf_fs::read_to_string(saved.join(GameCrashReports::LOG_FILE))
      .ok()
      .as_deref(),
    Some("the run's log")
  );
  assert_eq!(
    xrf_fs::read_to_string(saved.join(GameCrashReports::SETTINGS_FILE))
      .ok()
      .as_deref(),
    Some("[window]")
  );
}

#[test]
fn keeps_the_newest_reports_and_leaves_other_directories_alone() {
  let directory: PathBuf = temporary_directory("crash-reports-pruned");
  let reports: GameCrashReports = GameCrashReports::new(directory.clone());
  let foreign: PathBuf = directory.join("0000-placed-by-hand");

  xrf_fs::create_dir_all(&foreign).expect("a directory without a report is made");

  for process in 0..GameCrashReports::KEPT_REPORTS as u32 + 2 {
    let crash: GameCrashReport = GameCrashReport {
      process: 1000 + process,
      ..report(GameCrashCause::Panic, None, None)
    };

    reports.write(&crash, None).expect("the report is saved");
  }

  let mut names: Vec<String> = xrf_fs::read_dir(&directory)
    .expect("the store is read")
    .filter_map(Result::ok)
    .filter_map(|entry| entry.file_name().into_string().ok())
    .collect();

  names.sort();

  assert_eq!(names.len(), GameCrashReports::KEPT_REPORTS + 1, "{names:?}");
  assert_eq!(names[0], "0000-placed-by-hand");
  assert_eq!(names[1], "2026-12-07T19-23-25Z.1002", "the two oldest go");
}

#[test]
fn reports_a_native_crash_from_what_the_run_last_told_its_monitor() {
  let directory: PathBuf = temporary_directory("crash-monitor");
  let log: PathBuf = directory.join("run.log");
  let monitor: GameCrashMonitor = GameCrashMonitor::default();

  xrf_fs::create_dir_all(&directory).expect("the test directory is made");
  xrf_fs::write(&log, "the run's log").expect("the log is written");
  monitor.place_dump().expect_err("nothing is known of the run yet");

  let context: GameCrashContext = GameCrashContext {
    log_file: Some(log),
    reports: Some(directory.join("crashes")),
    ..GameCrashContext::of_run(&GameRunContext::new(create_run_info()))
  };

  monitor.take_context(serde_json::to_vec(&context).expect("the context is written"));

  let dump: PathBuf = monitor.place_dump().expect("the dump has a place");
  let saved: &Path = dump.parent().expect("the crash's directory");

  monitor.report_crash(None, Err(XrfError::internal("the disk is full")));

  let text: String = xrf_fs::read_to_string(saved.join(GameCrashReports::REPORT_FILE)).expect("the report is read");

  assert_eq!(
    dump.file_name().and_then(OsStr::to_str),
    Some(GameCrashReports::DUMP_FILE)
  );
  assert!(
    text.contains(
      "\nThe game stopped on a native crash: cause not known; no dump was saved: Internal error: the disk is full.\n\n\
       Build\n  Version: 0.1.0"
    ),
    "{text}"
  );
  assert!(saved.join(GameCrashReports::LOG_FILE).is_file());
}
