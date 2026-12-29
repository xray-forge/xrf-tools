//! Text of a crash report, for its file and for the dialog.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, UNIX_EPOCH};

use xrf_crash::{CrashCause, CrashMonitorHandler};
use xrf_error::XrfError;
use xrf_game_presentation::fixtures::fixture_run::create_run_info;
use xrf_game_presentation::{GameRunContext, GameRunInfo};
use xrf_logging::LogTimestamp;

use crate::crash::game_crash_cause::GameCrashCause;
use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_event::GameCrashEvent;
use crate::crash::game_crash_handler::GameCrashHandler;
use crate::crash::game_crash_message::GameCrashMessage;
use crate::crash::game_crash_monitor::GameCrashMonitor;
use crate::crash::game_crash_report::GameCrashReport;
use crate::crash::game_crash_reports::GameCrashReports;
use crate::crash::game_crash_watch::GameCrashWatch;
use crate::crash::game_first_panic::GameFirstPanic;
use crate::crash::game_freeze::GameFreeze;
use crate::crash::game_frozen_thread::GameFrozenThread;
use crate::crash::game_gpu_loss::GameGpuLoss;
use crate::tests::fixtures::temporary_directory;

fn panic_of(lines: usize) -> String {
  let mut text: String = String::from("Panicked on thread 'main' at src\\run\\game_play.rs:12:9: lost the level");

  for index in 1..lines {
    text.push_str(&format!("\n  {index}: frame {index}"));
  }

  text
}

fn context(log_file: Option<PathBuf>) -> GameCrashContext {
  GameCrashContext {
    process: 4242,
    log_file,
    settings_file: None,
    ..GameCrashContext::of_run(&GameRunContext::new(create_run_info()), true)
  }
}

fn report(cause: GameCrashCause, panic: Option<String>, log_file: Option<PathBuf>) -> GameCrashReport {
  GameCrashReport {
    cause,
    panic,
    context: context(log_file),
    // 2026-12-07T19:23:25.250Z.
    time: LogTimestamp::of_system_time(UNIX_EPOCH + Duration::from_millis(1_796_671_405_250)),
    dump_error: None,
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
       No crash report could be saved. The log of the run is:\n{}",
      log.display()
    )
  );
  assert_eq!(
    report(
      GameCrashCause::Error(String::from("the tree holds no definitions\\levels\\zaton.graph")),
      None,
      None
    )
    .format_summary(None),
    "The game stopped: the tree holds no definitions\\levels\\zaton.graph\n\nNo crash report and no log file could be saved."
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
  assert!(text.contains("\n\nFirst panic of the run:\nPanicked on thread 'main'"));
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

  let mut crash: GameCrashReport = report(GameCrashCause::Panic, Some(panic_of(2)), Some(log));

  crash.context.settings_file = Some(settings);

  let saved: PathBuf = GameCrashReports::new(directory.join("crashes"))
    .write(&crash)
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
  let unfinished: PathBuf = directory.join("2026-12-07T19-23-24Z.1");

  xrf_fs::create_dir_all(&foreign).expect("a directory without a report is made");
  xrf_fs::create_dir_all(&unfinished).expect("the directory is made");
  xrf_fs::write(unfinished.join(GameCrashReports::DUMP_FILE), "half").expect("a dump without a report is left");

  for process in 0..GameCrashReports::KEPT_REPORTS as u32 + 2 {
    let mut crash: GameCrashReport = report(GameCrashCause::Panic, None, None);

    crash.context.process = 1000 + process;
    reports.write(&crash).expect("the report is saved");
  }

  let freeze = || {
    report(
      GameCrashCause::Frozen(GameFreeze {
        threads: Vec::new(),
        end: None,
      }),
      None,
      None,
    )
  };

  let lost_gpu = |number: usize| {
    report(
      GameCrashCause::GpuLost(GameGpuLoss {
        number,
        reason: String::from("Device is lost"),
        gpu: String::from("a GPU"),
        memory: None,
        end: None,
      }),
      None,
      None,
    )
  };

  reports.write(&freeze()).expect("the freeze is saved");

  for number in 1..=GameCrashReports::KEPT_REPORTS + 1 {
    reports.write(&lost_gpu(number)).expect("the lost GPU is saved");
  }

  // The last report is written again, which takes no other's place.
  let mut again: GameCrashReport = report(GameCrashCause::Panic, None, None);

  again.context.process = 1000 + GameCrashReports::KEPT_REPORTS as u32 + 1;
  reports.write(&again).expect("the report is saved again");

  let mut names: Vec<String> = xrf_fs::read_dir(&directory)
    .expect("the store is read")
    .filter_map(Result::ok)
    .filter_map(|entry| entry.file_name().into_string().ok())
    .collect();

  names.sort();

  let (lost, names): (Vec<String>, Vec<String>) = names.into_iter().partition(|name| {
    Path::new(name)
      .extension()
      .is_some_and(|extension| extension == GameCrashReports::GPU_EXTENSION)
  });

  assert_eq!(lost.len(), GameCrashReports::KEPT_REPORTS, "{lost:?}");
  assert_eq!(names.len(), GameCrashReports::KEPT_REPORTS + 2, "{names:?}");
  assert_eq!(names[0], "0000-placed-by-hand");
  assert_eq!(
    names[1], "2026-12-07T19-23-25Z.1002",
    "the dump without a report and the two oldest go"
  );
  assert_eq!(
    names.last().map(String::as_str),
    Some("2026-12-07T19-23-25Z.4242.freeze"),
    "a freeze and a lost GPU take no crash's place"
  );
}

/// Monitor's half of a run that keeps its files in a directory of its own.
struct Watch {
  monitor: GameCrashMonitor,
  context: GameCrashContext,
}

impl Watch {
  fn start(name: &str) -> Self {
    let directory: PathBuf = temporary_directory(name);
    let log: PathBuf = directory.join("run.log");

    xrf_fs::create_dir_all(&directory).expect("the test directory is made");
    xrf_fs::write(&log, "the run's log").expect("the log is written");

    let watch: Self = Self {
      monitor: GameCrashMonitor::default(),
      context: GameCrashContext {
        reports: Some(directory.join("crashes")),
        ..context(Some(log))
      },
    };

    watch.tell(GameCrashEvent::Running);

    watch
  }

  fn tell(&self, event: GameCrashEvent) {
    let message: GameCrashMessage = GameCrashMessage {
      context: self.context.clone(),
      event,
    };

    self
      .monitor
      .take_message(serde_json::to_vec(&message).expect("the message is written"));
  }

  /// Panics as a run does: tells the panic, then has the dump written. Returns the crash's directory.
  fn panic(&self) -> PathBuf {
    self.tell(GameCrashEvent::Panicked(panic_of(3)));

    let file: PathBuf = self.monitor.place_dump(false).expect("the dump has a place");
    let directory: &Path = file.parent().expect("the crash's directory");

    assert_eq!(
      file.file_name().and_then(OsStr::to_str),
      Some(GameCrashReports::DUMP_FILE)
    );
    xrf_fs::create_dir_all(directory).expect("the crash's directory is made");
    xrf_fs::write(&file, "a dump").expect("the dump is written");
    self.monitor.take_dump(Ok(file.clone()));

    directory.to_path_buf()
  }

  /// Freezes as a run does: tells the freeze, then has the dump written. Returns the freeze's directory.
  fn freeze(&self) -> PathBuf {
    self.tell(GameCrashEvent::Frozen(GameFreeze {
      threads: vec![GameFrozenThread {
        name: String::from("main"),
        id: 7,
        seconds: 30,
      }],
      end: None,
    }));

    let file: PathBuf = self.monitor.place_dump(false).expect("the dump has a place");
    let directory: &Path = file.parent().expect("the freeze's directory");

    assert!(read_report(directory).contains(" for 30 s.\nNo dump was saved: it was not finished\n"));
    self.monitor.take_dump(Err(XrfError::internal("the disk is full")));
    assert!(read_report(directory).contains(" for 30 s.\nNo dump was saved: "));

    directory.to_path_buf()
  }

  /// Crashes natively as a run does, with the crash reported before its dump. Returns the crash's directory.
  fn crash(&self) -> PathBuf {
    self.monitor.report_crash(cause());

    let file: PathBuf = self.monitor.place_dump(true).expect("the crash's dump has a place");
    let directory: &Path = file.parent().expect("the crash's directory");

    assert!(read_report(directory).contains(".\nNo dump was saved: it was not finished\n"));
    self.monitor.take_dump(Ok(file.clone()));
    assert!(!read_report(directory).contains("No dump was saved"));

    directory.to_path_buf()
  }

  fn count_reports(&self) -> usize {
    xrf_fs::read_dir(self.context.reports.as_ref().expect("the store")).map_or(0, Iterator::count)
  }
}

fn read_report(directory: &Path) -> String {
  xrf_fs::read_to_string(directory.join(GameCrashReports::REPORT_FILE)).expect("the report is read")
}

fn cause() -> CrashCause {
  CrashCause::new(1)
}

#[test]
fn reports_a_native_crash_from_what_the_run_last_told_its_monitor() {
  let watch: Watch = Watch::start("crash-monitor-native");

  watch.monitor.report_crash(cause());

  let file: PathBuf = watch.monitor.place_dump(true).expect("the dump has a place");
  let saved: &Path = file.parent().expect("the crash's directory");

  watch.monitor.take_dump(Err(XrfError::internal("the disk is full")));

  let text: String = read_report(saved);

  assert!(
    text.contains(&format!(
      "\nThe game stopped on a native crash: {}.\nNo dump was saved: Internal error: the disk is full\n\nBuild\n",
      cause()
    )),
    "{text}"
  );
  assert!(saved.join(GameCrashReports::LOG_FILE).is_file());

  let dialog: String = watch.monitor.finish().expect("an attended run's player is told");

  assert!(dialog.starts_with("The game stopped on a native crash: "));
  assert!(dialog.ends_with(&saved.display().to_string()), "{dialog}");
}

#[test]
fn reports_a_panic_beside_the_dump_taken_at_it_and_no_crash_after_it() {
  let mut watch: Watch = Watch::start("crash-monitor-panic");

  watch.context.is_attended = false;

  let saved: PathBuf = watch.panic();

  watch.tell(GameCrashEvent::Stopped(GameCrashCause::Panic));
  watch.monitor.report_crash(cause());
  watch.monitor.place_dump(true).expect_err("the run has its report");
  watch
    .monitor
    .take_dump(Err(XrfError::internal("the run has its report")));

  let text: String = read_report(&saved);

  assert!(text.contains("\nThe game stopped on a panic.\n\nBuild"), "{text}");
  assert!(text.ends_with("frame 2\n"));
  assert_eq!(watch.monitor.finish(), None, "nobody watches the run");
  assert!(saved.join(GameCrashReports::DUMP_FILE).is_file());
  assert_eq!(watch.count_reports(), 1);
}

#[test]
fn reports_a_run_that_vanished_after_its_panic() {
  let watch: Watch = Watch::start("crash-monitor-vanished");
  let saved: PathBuf = watch.panic();
  let dialog: String = watch.monitor.finish().expect("the player is told");

  assert!(dialog.starts_with("The game panicked and then ended without telling why.\n\nPanicked on thread 'main'"));
  assert!(read_report(&saved).ends_with("frame 2\n"));
  assert!(saved.join(GameCrashReports::DUMP_FILE).is_file());
}

#[test]
fn keeps_nothing_of_a_run_that_survived_its_panic_and_ended_well() {
  let watch: Watch = Watch::start("crash-monitor-survived");
  let saved: PathBuf = watch.panic();

  watch.tell(GameCrashEvent::Ended);

  assert_eq!(watch.monitor.finish(), None);
  assert!(!saved.exists());
}

#[test]
fn tells_the_end_of_a_freeze_in_its_report_and_tells_no_player_of_it() {
  let read_end = |name: &str, events: &[GameCrashEvent]| {
    let watch: Watch = Watch::start(name);
    let saved: PathBuf = watch.freeze();

    for event in events {
      watch.tell(event.clone());
    }

    assert_eq!(watch.monitor.finish(), None);
    assert_eq!(watch.count_reports(), 1);

    let text: String = read_report(&saved);
    let (_, end) = text.split_once(" for 30 s.").expect("the freeze");

    end
      .split_once("\nNo dump was saved")
      .map(|(end, _)| String::from(end))
      .expect("the end of the line")
  };

  assert_eq!(
    read_end(
      "crash-monitor-recovered",
      &[GameCrashEvent::Unfrozen { seconds: 34 }, GameCrashEvent::Ended]
    ),
    " It went on after 34 s."
  );
  assert_eq!(
    read_end("crash-monitor-frozen-ended", &[GameCrashEvent::Ended]),
    " It went on, and ended well at once."
  );
  assert_eq!(
    read_end("crash-monitor-frozen-killed", &[GameCrashEvent::Running]),
    " The process ended before it was seen to go on."
  );
}

#[test]
fn reports_a_crash_in_a_freeze_apart_from_it() {
  let watch: Watch = Watch::start("crash-monitor-frozen-crash");
  let frozen: PathBuf = watch.freeze();
  let crashed: PathBuf = watch.crash();

  assert_ne!(frozen, crashed);
  assert!(read_report(&crashed).contains("\nThe game stopped on a native crash: "));
  assert!(watch.monitor.finish().is_some(), "the player is told of the crash");
  assert!(read_report(&frozen).contains(" for 30 s. It then crashed, which has a report of its own.\n"));
}

#[test]
fn keeps_the_dumps_of_a_freeze_a_panic_and_a_crash_at_one_time_apart() {
  let watch: Watch = Watch::start("crash-monitor-at-once");
  let freeze: GameFreeze = GameFreeze {
    threads: Vec::new(),
    end: None,
  };

  watch.tell(GameCrashEvent::Frozen(freeze));
  watch.tell(GameCrashEvent::Panicked(panic_of(3)));
  watch.monitor.report_crash(cause());

  let is_freeze = |is_crash: bool| -> bool {
    let file: PathBuf = watch.monitor.place_dump(is_crash).expect("the dump has a place");

    watch.monitor.take_dump(Ok(file.clone()));

    file
      .parent()
      .and_then(Path::extension)
      .is_some_and(|extension| extension == GameCrashReports::FREEZE_EXTENSION)
  };

  assert!(!is_freeze(true), "the crash's dump is asked for before the freeze's");
  assert!(is_freeze(false));
}

#[test]
fn keeps_one_dump_of_a_run_that_survived_its_panic_and_then_crashed() {
  let watch: Watch = Watch::start("crash-monitor-survived-crash");
  let survived: PathBuf = watch.panic();

  // Reports are named by their second.
  thread::sleep(Duration::from_millis(1_100));

  let crashed: PathBuf = watch.crash();

  assert!(!survived.exists());
  assert!(read_report(&crashed).contains("\nThe game stopped on a native crash: "));
  assert!(read_report(&crashed).ends_with("frame 2\n"), "the panic is told too");
}

#[test]
fn reports_nothing_of_a_run_without_a_panic_that_was_ended_from_outside() {
  let watch: Watch = Watch::start("crash-monitor-killed");

  assert_eq!(watch.monitor.finish(), None);
  assert_eq!(watch.count_reports(), 0);

  let silent: GameCrashMonitor = GameCrashMonitor::default();

  silent.report_crash(cause());
  silent.place_dump(true).expect_err("nothing is known of the run");

  assert_eq!(silent.finish(), None);
}

#[test]
fn reports_its_end_itself_when_no_monitor_answers() {
  let directory: PathBuf = temporary_directory("crash-unwatched");
  let mut info: GameRunInfo = create_run_info();

  info.paths.crashes = Some(directory.clone());

  let run: Arc<GameRunContext> = Arc::new(GameRunContext::new(info));
  let handler: GameCrashHandler = GameCrashHandler {
    is_attended: false,
    // The test's own executable refuses the monitor's flag, so none answers.
    watch: Some(GameCrashWatch::start(&run, false)),
    run,
  };

  handler.stop(GameCrashCause::Error(String::from("the tree is missing")));

  let saved: PathBuf = xrf_fs::read_dir(&directory)
    .expect("the store is read")
    .filter_map(Result::ok)
    .map(|entry| entry.path())
    .next()
    .expect("a report");

  assert!(read_report(&saved).contains("\nThe game stopped: the tree is missing\n"));
}

#[test]
fn holds_a_second_panic_until_the_first_is_reported() {
  let first: Arc<GameFirstPanic> = Arc::new(GameFirstPanic::new());
  let is_reported: Arc<AtomicBool> = Arc::default();

  assert!(first.claim());

  let second: JoinHandle<bool> = thread::spawn({
    let first: Arc<GameFirstPanic> = Arc::clone(&first);
    let is_reported: Arc<AtomicBool> = Arc::clone(&is_reported);

    move || {
      assert!(!first.claim());
      first.wait(Duration::from_secs(20));

      is_reported.load(Ordering::Acquire)
    }
  });

  thread::sleep(Duration::from_millis(50));
  is_reported.store(true, Ordering::Release);
  first.finish();

  assert!(second.join().expect("the second thread ends"));

  let stuck: GameFirstPanic = GameFirstPanic::new();

  stuck.wait(Duration::from_millis(1));
  assert_eq!(stuck.get(), None);
}
