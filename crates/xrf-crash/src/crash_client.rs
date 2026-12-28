#![expect(unsafe_code, reason = "the crash callback runs in a process whose state is broken")]

use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crash_handler::{CrashContext, CrashEventResult, CrashHandler};
use minidumper::{Client, SocketName};
use xrf_error::{XrfError, XrfResult};

use crate::crash_cause::CrashCause;
use crate::crash_message::CrashMessage;

/// Connection of the watched program to its monitor, which catches native crashes until it drops. A process holds one.
pub struct CrashClient {
  handler: CrashHandler,
  /// Connection of the messages. Crashes have their own, since a crash may come amid a message.
  messages: Mutex<Client>,
  /// Monitor's standard input. The system closes it however this process ends, which ends the monitor.
  _lifeline: Option<ChildStdin>,
}

impl CrashClient {
  /// `CREATE_NO_WINDOW` and `CREATE_NEW_PROCESS_GROUP`: no console window, and no Ctrl+C of the program's console.
  #[cfg(windows)]
  const MONITOR_FLAGS: u32 = 0x0800_0000 | 0x0000_0200;

  /// Time a started monitor has to answer.
  const START_LIMIT: Duration = Duration::from_secs(10);

  /// Pause between tries to connect to a monitor that is starting.
  const CONNECT_PAUSE: Duration = Duration::from_millis(10);

  /// Starts `monitor` as this process's monitor, with the socket as its last argument, and starts catching native
  /// crashes. `name` names the socket. The monitor finds it by
  /// [`CrashMonitor::find_socket`](crate::CrashMonitor::find_socket).
  ///
  /// # Errors
  ///
  /// Returns an error when the monitor does not start or answer, or when the process already catches its crashes.
  pub fn start(name: &str, mut monitor: Command) -> XrfResult<Self> {
    let socket: PathBuf = Self::get_socket(name, std::process::id());

    // The program's own streams may be a protocol's, and a monitor holding them would keep them open.
    monitor
      .arg(&socket)
      .stdin(Stdio::piped())
      .stdout(Stdio::null())
      .stderr(Stdio::null());

    // A Ctrl+C in the terminal must not end the monitor before the program.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut monitor, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut monitor, Self::MONITOR_FLAGS);

    let mut monitor: Child = monitor.spawn()?;
    let lifeline: Option<ChildStdin> = monitor.stdin.take();

    Self::connect(&socket, lifeline).inspect_err(|_| {
      let _ = monitor.kill();
      let _ = monitor.wait();
    })
  }

  /// Returns the socket of the monitor of `process`.
  pub(crate) fn get_socket(name: &str, process: u32) -> PathBuf {
    std::env::temp_dir().join(format!("{name}-{process}.sock"))
  }

  fn connect(socket: &Path, lifeline: Option<ChildStdin>) -> XrfResult<Self> {
    let deadline: Instant = Instant::now() + Self::START_LIMIT;
    let messages: Client = Self::open(socket, deadline)?;
    let crashes: Client = Self::open(socket, deadline)?;

    // SAFETY: the callback only writes to and reads from an open socket, with no allocation and no lock.
    let event = unsafe { crash_handler::make_crash_event(move |context| Self::report(&crashes, context)) };
    let handler: CrashHandler =
      CrashHandler::attach(event).map_err(|error| XrfError::internal(format!("crashes cannot be caught: {error}")))?;

    Ok(Self {
      handler,
      messages: Mutex::new(messages),
      _lifeline: lifeline,
    })
  }

  /// Sends `context`, which the monitor keeps for a crash in place of the one before.
  ///
  /// # Errors
  ///
  /// Returns an error when the monitor is gone.
  pub fn send_context(&self, context: &[u8]) -> XrfResult<()> {
    let messages: MutexGuard<'_, Client> = self.lock();

    for part in context.chunks(CrashMessage::PART_SIZE) {
      Self::send(&messages, CrashMessage::CONTEXT_PART, part)?;
    }

    Self::send(&messages, CrashMessage::CONTEXT_END, &[])
  }

  /// Has the monitor write a dump of this process to `file`, as of the calling thread, and waits for it. The monitor
  /// makes the file's directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the monitor is gone, cannot write the file or has already written this process's dump.
  pub fn request_dump(&self, file: &Path) -> XrfResult<()> {
    let name: &str = file
      .to_str()
      .ok_or_else(|| XrfError::invalid(format!("the dump's path '{}' is not UTF-8", file.display())))?;

    Self::send(&self.lock(), CrashMessage::DUMP_FILE, name.as_bytes())?;

    #[cfg(windows)]
    let is_asked: bool = matches!(self.handler.simulate_exception(None), CrashEventResult::Handled(true));
    #[cfg(target_os = "macos")]
    let is_asked: bool = self.handler.simulate_exception(None);

    if !is_asked {
      return Err(XrfError::internal("the crash monitor did not answer"));
    }

    // The answer says that the monitor is done, not that it could write.
    if file.is_file() {
      Ok(())
    } else {
      Err(XrfError::internal(format!(
        "the crash monitor could not write '{}'",
        file.display()
      )))
    }
  }

  fn lock(&self) -> MutexGuard<'_, Client> {
    self.messages.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Sends a message and waits until the monitor has read it, so messages never fill the socket.
  fn send(messages: &Client, kind: u32, message: &[u8]) -> XrfResult<()> {
    messages
      .send_message(kind, message)
      .and_then(|()| messages.ping())
      .map_err(|error| XrfError::internal(format!("the crash monitor is gone: {error}")))
  }

  fn open(socket: &Path, deadline: Instant) -> XrfResult<Client> {
    loop {
      match Client::with_name(SocketName::Path(socket)) {
        Ok(client) => return Ok(client),
        Err(error) if Instant::now() >= deadline => {
          return Err(XrfError::internal(format!("no crash monitor answers: {error}")));
        }
        Err(_) => thread::sleep(Self::CONNECT_PAUSE),
      }
    }
  }

  /// Asks for the dump of a crash, on the crashed thread or the handler's.
  fn report(crashes: &Client, context: &CrashContext) -> CrashEventResult {
    // The monitor may read a crash before an earlier message, so the cause's receipt is waited for. It also tells a
    // gone monitor at once, which a request for a dump learns only after its time limit on macOS.
    let is_dumped: bool = crashes
      .send_message(CrashMessage::CAUSE, CrashCause::of_context(context).to_bytes())
      .and_then(|()| crashes.ping())
      .and_then(|()| crashes.request_dump(context))
      .is_ok();

    CrashEventResult::Handled(is_dumped && !Self::is_left_to_runtime(context))
  }

  /// Returns whether the C runtime must end the process after the crash. A handled one would play on after an invalid
  /// argument, and exit with code 0 after a pure virtual call.
  #[cfg(windows)]
  fn is_left_to_runtime(context: &CrashContext) -> bool {
    use crash_handler::ExceptionCode;

    [ExceptionCode::InvalidParameter as i32, ExceptionCode::Purecall as i32].contains(&context.exception_code)
  }

  #[cfg(target_os = "macos")]
  const fn is_left_to_runtime(_context: &CrashContext) -> bool {
    false
  }
}
