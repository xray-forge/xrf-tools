use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use std::{io, thread};

use minidumper::{Server, SocketName};
use xrf_error::{XrfError, XrfResult};

use crate::crash_monitor_handler::CrashMonitorHandler;
use crate::crash_monitor_server::CrashMonitorServer;
use crate::crash_monitor_watchdog::CrashMonitorWatchdog;

/// Monitor of one program's crashes, run in a process of its own.
pub struct CrashMonitor;

impl CrashMonitor {
  /// Returns the socket to serve when this process was started as a monitor, with `flag` as its first argument, else
  /// `None`. Ask before anything else a start does.
  pub fn find_socket(flag: &str) -> Option<PathBuf> {
    let mut arguments = std::env::args_os().skip(1);

    (arguments.next()? == flag).then(|| arguments.next().map(PathBuf::from))?
  }

  /// Serves the program that started this process on `socket` until that program's process is gone, giving its crashes
  /// to `handler`.
  ///
  /// # Errors
  ///
  /// Returns an error when the socket cannot be opened or fails. A call of the handler that takes over ten seconds ends
  /// the process instead, so the program does not wait for ever.
  pub fn run(socket: &Path, handler: Arc<impl CrashMonitorHandler + 'static>) -> XrfResult<()> {
    Self::run_within(CrashMonitorWatchdog::LIMIT, socket, handler)
  }

  /// Does as [`Self::run`], with another `limit` of a call.
  pub(crate) fn run_within(
    limit: Duration,
    socket: &Path,
    handler: Arc<impl CrashMonitorHandler + 'static>,
  ) -> XrfResult<()> {
    let mut server: Server = Server::with_name(SocketName::Path(socket))
      .map_err(|error| XrfError::internal(format!("the socket '{}' cannot be opened: {error}", socket.display())))?;
    let is_ended: Arc<AtomicBool> = Arc::default();
    let ended: Arc<AtomicBool> = Arc::clone(&is_ended);

    // The program writes nothing here, so the input ends when the program does, connected or not.
    thread::spawn(move || {
      let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());

      ended.store(true, Ordering::Relaxed);
    });

    server
      .run(Box::new(CrashMonitorServer::new(handler, limit)), &is_ended, None)
      .map_err(|error| XrfError::internal(format!("the crash monitor stopped: {error}")))
  }
}
