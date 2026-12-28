use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use minidumper::{Error, LoopAction, MinidumpBinary, ServerHandler};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;

use crate::crash_cause::CrashCause;
use crate::crash_message::CrashMessage;
use crate::crash_monitor_handler::CrashMonitorHandler;

/// Messages of the client, read into what the handler takes.
pub(crate) struct CrashMonitorServer<H> {
  handler: H,
  /// Set once a dump was asked for, which ends the monitor after the answer. An abort follows a panic's dump and is no
  /// second crash.
  is_finished: Arc<AtomicBool>,
  received: Mutex<Received>,
}

#[derive(Default)]
struct Received {
  /// Parts of a context that has not ended.
  context: Vec<u8>,
  /// File the program asked its dump to be written to; `None` for a native crash.
  requested: Option<PathBuf>,
  /// File the dump is being written to.
  written: Option<PathBuf>,
  cause: Option<CrashCause>,
}

impl<H: CrashMonitorHandler> CrashMonitorServer<H> {
  pub(crate) fn new(handler: H, is_finished: Arc<AtomicBool>) -> Self {
    Self {
      handler,
      is_finished,
      received: Mutex::default(),
    }
  }

  fn lock(&self) -> MutexGuard<'_, Received> {
    self.received.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl<H: CrashMonitorHandler> ServerHandler for CrashMonitorServer<H> {
  fn create_minidump_file(&self) -> io::Result<(File, PathBuf)> {
    self.is_finished.store(true, Ordering::Relaxed);

    let requested: Option<PathBuf> = self.lock().requested.clone();
    let path: PathBuf = match requested {
      Some(path) => path,
      None => self.handler.place_dump().map_err(io::Error::other)?,
    };

    if let Some(directory) = path.parent() {
      xrf_fs::create_dir_all(directory)?;
    }

    let file: File = File::create(&path)?;

    self.lock().written = Some(path.clone());

    Ok((file, path))
  }

  fn on_minidump_created(&self, result: Result<MinidumpBinary, Error>) -> LoopAction {
    let mut received: MutexGuard<'_, Received> = self.lock();
    let written: Option<PathBuf> = received.written.take();
    let is_requested: bool = received.requested.take().is_some();
    let cause: Option<CrashCause> = received.cause.take();

    drop(received);

    let dump: XrfResult<PathBuf> = match result {
      Ok(dump) => Ok(dump.path),
      Err(error) => {
        // Half a dump opens in no debugger.
        if let Some(path) = written {
          let _ = xrf_fs::remove_file(path);
        }

        Err(XrfError::internal(format!("the dump cannot be written: {error}")))
      }
    };

    if !is_requested {
      self.handler.report_crash(cause, dump);
    }

    LoopAction::Continue
  }

  fn on_message(&self, kind: u32, buffer: Vec<u8>) {
    let mut received: MutexGuard<'_, Received> = self.lock();

    match kind {
      CrashMessage::CONTEXT_PART => received.context.extend(buffer),
      CrashMessage::CONTEXT_END => {
        let context: Vec<u8> = std::mem::take(&mut received.context);

        drop(received);
        self.handler.take_context(context);
      }
      CrashMessage::DUMP_FILE => received.requested = String::from_utf8(buffer).ok().map(PathBuf::from),
      CrashMessage::CAUSE => received.cause = CrashCause::from_bytes(&buffer),
      _ => {}
    }
  }
}
