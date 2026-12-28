use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use minidumper::{Error, LoopAction, MinidumpBinary, ServerHandler};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;

use crate::crash_cause::CrashCause;
use crate::crash_message::CrashMessage;
use crate::crash_monitor_handler::CrashMonitorHandler;
use crate::crash_monitor_watchdog::CrashMonitorWatchdog;

/// Messages of the client, read into what the handler takes.
pub(crate) struct CrashMonitorServer<H> {
  handler: Arc<H>,
  watchdog: CrashMonitorWatchdog,
  received: Mutex<Received>,
}

#[derive(Default)]
struct Received {
  /// Parts of a message that has not ended.
  parts: Vec<u8>,
  /// File the dump is being written to.
  written: Option<PathBuf>,
  /// Whether the next dump is of a native crash, not one the program asked for.
  is_crash: bool,
}

impl<H: CrashMonitorHandler> CrashMonitorServer<H> {
  /// Creates the server of `handler`. A call of it that takes over `limit` ends the process.
  pub(crate) fn new(handler: Arc<H>, limit: Duration) -> Self {
    Self {
      handler,
      watchdog: CrashMonitorWatchdog::start(limit),
      received: Mutex::default(),
    }
  }

  fn lock(&self) -> MutexGuard<'_, Received> {
    self.received.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Creates the dump's file, with its directory, where the handler places it.
  fn create_dump(&self) -> XrfResult<(File, PathBuf)> {
    let is_crash: bool = std::mem::take(&mut self.lock().is_crash);
    let path: PathBuf = self.handler.place_dump(is_crash)?;

    if let Some(directory) = path.parent() {
      xrf_fs::create_dir_all(directory)?;
    }

    Ok((File::create(&path)?, path))
  }

  /// Gives the handler the end of the dump.
  fn finish_dump(&self, dump: XrfResult<PathBuf>) {
    self.handler.take_dump(dump);
    self.watchdog.leave();
  }
}

impl<H: CrashMonitorHandler> ServerHandler for CrashMonitorServer<H> {
  fn create_minidump_file(&self) -> io::Result<(File, PathBuf)> {
    self.watchdog.enter();

    match self.create_dump() {
      Ok((file, path)) => {
        self.lock().written = Some(path.clone());

        Ok((file, path))
      }
      // The server tells nothing more of a dump without a file.
      Err(error) => {
        let failed: io::Error = io::Error::other(error.to_string());

        self.finish_dump(Err(error));

        Err(failed)
      }
    }
  }

  fn on_minidump_created(&self, result: Result<MinidumpBinary, Error>) -> LoopAction {
    let written: Option<PathBuf> = self.lock().written.take();

    self.finish_dump(match result {
      Ok(dump) => Ok(dump.path),
      Err(error) => {
        // Half a dump opens in no debugger.
        if let Some(path) = written {
          let _ = xrf_fs::remove_file(path);
        }

        Err(XrfError::internal(format!("the dump cannot be written: {error}")))
      }
    });

    LoopAction::Continue
  }

  fn on_message(&self, kind: u32, buffer: Vec<u8>) {
    let mut received: MutexGuard<'_, Received> = self.lock();

    match kind {
      CrashMessage::PART => received.parts.extend(buffer),
      CrashMessage::END => {
        let message: Vec<u8> = std::mem::take(&mut received.parts);

        drop(received);
        self.watchdog.enter();
        self.handler.take_message(message);
        self.watchdog.leave();
      }
      CrashMessage::CAUSE => {
        received.is_crash = true;

        drop(received);

        if let Some(cause) = CrashCause::from_bytes(&buffer) {
          self.watchdog.enter();
          self.handler.report_crash(cause);
          self.watchdog.leave();
        }
      }
      _ => {}
    }
  }
}
