//! Holds what a crash says: the whole report for its file, and for the dialog the cause, the panic cut to its first
//! lines and where the report is.

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use xrf_logging::LogTimestamp;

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

fn report(error: Option<&str>, panic: Option<String>, log_file: Option<PathBuf>) -> GameCrashReport {
  GameCrashReport {
    error: error.map(String::from),
    panic,
    version: String::from("0.1.0"),
    command_line: vec![
      String::from("C:\\Games\\X R F\\xrf-game.exe"),
      String::from("--seed"),
      String::from("7"),
    ],
    process: 4242,
    // 2026-12-07T19:23:25.250Z.
    time: LogTimestamp::of_system_time(UNIX_EPOCH + Duration::from_millis(1_796_671_405_250)),
    uptime: Duration::from_millis(4_100),
    log_file,
  }
}

#[test]
fn tells_a_panic_by_its_first_lines_and_points_at_the_reports_directory() {
  let text: String = report(None, Some(panic_of(GameCrashReport::PANIC_LINES + 4)), None)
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
      Some("the game's loop faulted at tick 266"),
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
    report(Some("the tree holds no spawns\\all.spawn"), None, None).format_summary(None),
    "The game stopped: the tree holds no spawns\\all.spawn\n\nNo log file was written."
  );
}

#[test]
fn keeps_the_whole_panic_and_the_runs_identity_in_the_reports_file() {
  let text: String = report(None, Some(panic_of(GameCrashReport::PANIC_LINES + 4)), None).to_string();

  assert!(text.starts_with("XRF game crash report\n\nTime: 2026-12-07T19:23:25.250Z\nUptime: 4.1s\nVersion: 0.1.0\n"));
  assert!(
    text.contains("\nProcess: 4242\nCommand line: \"C:\\Games\\X R F\\xrf-game.exe\" --seed 7\nLog: none written\n")
  );
  assert!(text.contains("\n\nThe game stopped on a panic.\n\nPanicked on thread 'main'"));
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
    .write(&report(None, Some(panic_of(2)), Some(log)), Some(&settings))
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
      ..report(None, None, None)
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
