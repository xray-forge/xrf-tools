use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use minidumper::{Server, SocketName};
use xrf_error::{XrfError, XrfResult};

use crate::crash_monitor_handler::CrashMonitorHandler;
use crate::crash_monitor_server::CrashMonitorServer;

/// Monitor of one program's crashes, run in a process of its own.
pub struct CrashMonitor;

impl CrashMonitor {
  /// Returns the socket to serve when this process was started as a monitor, with `flag` as its first argument, else
  /// `None`. Ask before anything else a start does.
  pub fn find_socket(flag: &str) -> Option<PathBuf> {
    let mut arguments = std::env::args_os().skip(1);

    (arguments.next()? == flag).then(|| arguments.next().map(PathBuf::from))?
  }

  /// Serves the program that started this process on `socket` until it ends or has its dump, giving its crashes to
  /// `handler`.
  ///
  /// # Errors
  ///
  /// Returns an error when the socket cannot be opened or fails.
  pub fn run(socket: &Path, handler: impl CrashMonitorHandler + 'static) -> XrfResult<()> {
    let mut server: Server = Server::with_name(SocketName::Path(socket))
      .map_err(|error| XrfError::internal(format!("the socket '{}' cannot be opened: {error}", socket.display())))?;
    let is_finished: Arc<AtomicBool> = Arc::default();
    let is_ended: Arc<AtomicBool> = Arc::clone(&is_finished);

    // The program writes nothing here, so the input ends when the program does, connected or not.
    thread::spawn(move || {
      let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());

      is_ended.store(true, Ordering::Relaxed);
    });

    server
      .run(
        Box::new(CrashMonitorServer::new(handler, Arc::clone(&is_finished))),
        &is_finished,
        None,
      )
      .map_err(|error| XrfError::internal(format!("the crash monitor stopped: {error}")))
  }
}
