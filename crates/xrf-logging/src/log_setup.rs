use std::fs::File;
use std::panic;
use std::path::PathBuf;
use std::sync::Arc;

use env_logger::{Builder, Logger, Target};
use log::{LevelFilter, SetLoggerError};

use crate::file::log_run::LogRun;
use crate::levels::log_levels::LogLevels;
use crate::line::log_layout::LogLayout;
use crate::log_sink::LogSink;
use crate::panic::log_panic::LogPanic;
use crate::tail::log_tail::LogTail;
use crate::tail::log_tee::LogTee;
use crate::tail::log_watches::LogWatches;

/// How a process starts logging: its logger, writing to the console and to this run's log file, panics included.
pub struct LogSetup {
  /// The application's name, which its log files are named by and its first line says, such as `xrf-app`.
  pub application: &'static str,
  pub version: String,
  /// Where the run's log may be made, best first.
  pub directories: Vec<PathBuf>,
  /// Which records the logger takes: the rules it starts with, and the levels set over them while it runs by whoever
  /// holds them too.
  pub levels: Arc<LogLevels>,
  /// Where the application's own viewer takes the records it shows, beside the console and the file; none for one
  /// that shows none.
  pub tail: Option<Arc<LogTail>>,
  /// The watches the application arms to wait for a record, shown every record the levels pass; none for one that
  /// waits for none.
  pub watches: Option<Arc<LogWatches>>,
}

impl LogSetup {
  /// Installs the process's logger and answers this run, none where no directory took its log.
  ///
  /// Records pass the levels and go to the console and to this run's log file. The first line names the application at
  /// its version and the file, or why no file opened.
  ///
  /// # Panics
  ///
  /// Where the process already has a logger: call it once, before anything logs, so nothing logged early is lost.
  pub fn install(self) -> Option<LogRun> {
    let Self {
      application,
      version,
      directories,
      levels,
      tail,
      watches,
    } = self;

    match LogRun::open(application, &directories) {
      Ok(run) => match run.log.file.try_clone() {
        Ok(file) => {
          Self::start(levels, Some(file), tail, watches);
          log::info!("{application} {version} logging to '{}'", run.log.path.display());

          Some(run)
        }
        Err(error) => {
          Self::start(levels, None, tail, watches);
          log::warn!(
            "{application} {version} logging to the console alone, '{}' not writable: {error}",
            run.log.path.display()
          );

          None
        }
      },
      Err(refusals) => {
        Self::start(levels, None, tail, watches);
        log::warn!("{application} {version} logging to the console alone, no log file opening: {refusals}");

        None
      }
    }
  }

  /// Installs the process's logger, deciding by `levels`, writing to the console and to `file` where the run has one,
  /// each record also kept by `tail` and shown `watches` where there are, and has it log panics.
  fn start(levels: Arc<LogLevels>, file: Option<File>, tail: Option<Arc<LogTail>>, watches: Option<Arc<LogWatches>>) {
    let mut builder: Builder = env_logger::builder();

    LogLayout::configure(&mut builder);
    // The levels decide before the logger is called, so it lets through whatever reaches it.
    builder.filter_level(LevelFilter::Trace);
    builder.target(Target::Pipe(Box::new(LogSink::new(file))));

    let logger: Logger = builder.build();
    let installed: Result<(), SetLoggerError> = log::set_boxed_logger(Box::new(LogTee {
      logger,
      levels: Arc::clone(&levels),
      tail,
      watches,
    }));

    if let Err(error) = installed {
      panic!("the process already has a logger: {error}");
    }

    levels.install();
    Self::log_panics();
  }

  /// Writes a panic to the log, with its thread and backtrace (`LogPanic`), flushed, before the default hook reports
  /// it: a release build without a console would lose it, one that aborts on panic stops before any later flush, and
  /// a process whose standard error nobody reads, as the game's under the bridge, keeps the default hook's backtrace to
  /// itself.
  fn log_panics() {
    let default = panic::take_hook();

    panic::set_hook(Box::new(move |info| {
      log::error!("{}", LogPanic::capture(info));
      log::logger().flush();
      default(info);
    }));
  }
}
