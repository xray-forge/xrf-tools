#![expect(unsafe_code, reason = "the crash callback runs in a process whose state is broken")]

use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crash_handler::{CrashContext, CrashEventResult, CrashHandler};
use minidumper::{Client, SocketName};
use xrf_error::{XrfError, XrfResult};
use xrf_process::Process;

use crate::crash_cause::CrashCause;
use crate::crash_connections::CrashConnections;
use crate::crash_message::CrashMessage;

/// Connection of the watched program to its monitor, which catches native crashes until it drops. A process holds one.
pub struct CrashClient {
  handler: CrashHandler,
  /// Connection of the messages. Crashes have their own, since a crash may come amid a message.
  messages: Mutex<Client>,
  /// Dumps asked for so far, locked through each.
  asked: Mutex<usize>,
  /// Thread that the dump being asked for is of; [`Self::ASKING_THREAD`] for the one that asks.
  subject: Arc<AtomicU32>,
  /// Monitor's standard input. The system closes it however this process ends, which ends the monitor.
  _lifeline: Option<ChildStdin>,
}

impl CrashClient {
  /// Dumps that a process may ask for. One more is left for a crash.
  pub const ASKED_DUMPS: usize = CrashConnections::COUNT - 1;

  /// Id that no system gives a thread.
  const ASKING_THREAD: u32 = 0;

  /// `CREATE_NO_WINDOW` and `CREATE_NEW_PROCESS_GROUP`: no console window, and no Ctrl+C of the program's console.
  #[cfg(windows)]
  const MONITOR_FLAGS: u32 = 0x0800_0000 | 0x0000_0200;

  /// Exit code of a process that crashed on macOS, as a shell tells a segmentation fault.
  #[cfg(target_os = "macos")]
  const CRASH_CODE: u8 = 139;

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
  /// Returns an error when the monitor does not start or answer, or when the process already catches its crashes. So it
  /// does under a debugger on macOS, whose breakpoints would be taken for crashes.
  pub fn start(name: &str, mut monitor: Command) -> XrfResult<Self> {
    #[cfg(target_os = "macos")]
    if Process::is_current_traced() {
      return Err(XrfError::unsupported(
        "a debugger follows the process, and gets its crashes",
      ));
    }

    let socket: PathBuf = Self::get_socket(name, std::process::id());

    // The program's own streams may be a protocol's or a pipe's, and a monitor holding them would keep them open.
    Process::withhold_streams();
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
    let (crashes, messages): (CrashConnections, Client) = CrashConnections::open(|| Self::open(socket, deadline))?;
    let subject: Arc<AtomicU32> = Arc::new(AtomicU32::new(Self::ASKING_THREAD));
    let asked: Arc<AtomicU32> = Arc::clone(&subject);

    // SAFETY: the callback takes no lock and allocates nothing itself, and only writes to and reads from open sockets.
    // Windows may allocate for a thread's first use of a socket, which no crash handler inside the process can rule out.
    let event = unsafe {
      crash_handler::make_crash_event(move |context| Self::report(&crashes, context, asked.load(Ordering::Relaxed)))
    };
    let handler: CrashHandler =
      CrashHandler::attach(event).map_err(|error| XrfError::internal(format!("crashes cannot be caught: {error}")))?;

    Ok(Self {
      handler,
      messages: Mutex::new(messages),
      asked: Mutex::default(),
      subject,
      _lifeline: lifeline,
    })
  }

  /// Sends `message` to the monitor's handler, and waits until the handler has taken it.
  ///
  /// # Errors
  ///
  /// Returns an error when the monitor is gone.
  pub fn send_message(&self, message: &[u8]) -> XrfResult<()> {
    let messages: MutexGuard<'_, Client> = self.lock();

    for part in message.chunks(CrashMessage::PART_SIZE) {
      Self::send(&messages, CrashMessage::PART, part)?;
    }

    Self::send(&messages, CrashMessage::END, &[])
  }

  /// Has the monitor dump this process, as of the calling thread, and waits for it. The monitor's handler learns
  /// whether the dump was written.
  ///
  /// # Errors
  ///
  /// Returns an error when the monitor is gone, or when the process has had its [`Self::ASKED_DUMPS`].
  pub fn request_dump(&self) -> XrfResult<()> {
    self.request_dump_of(Self::ASKING_THREAD)
  }

  /// Does as [`Self::request_dump`], as of `thread`: its id on Windows, or its Mach port's name on macOS.
  ///
  /// # Errors
  ///
  /// Returns an error as [`Self::request_dump`] does.
  pub fn request_dump_of(&self, thread: u32) -> XrfResult<()> {
    let mut asked: MutexGuard<'_, usize> = self.asked.lock().unwrap_or_else(PoisonError::into_inner);

    if *asked == Self::ASKED_DUMPS {
      return Err(XrfError::invalid("the process has had its dumps"));
    }

    *asked += 1;
    self.subject.store(thread, Ordering::Relaxed);

    #[cfg(windows)]
    let is_dumped: bool = matches!(self.handler.simulate_exception(None), CrashEventResult::Handled(true));
    #[cfg(target_os = "macos")]
    let is_dumped: bool = self.handler.simulate_exception(None);

    if !is_dumped {
      return Err(XrfError::internal("the crash monitor did not answer"));
    }

    // On macOS a request counts as answered after 5 s, so only an answer to this tells that the dump has ended.
    self.lock().ping().map_err(|error| Self::gone(&error))
  }

  fn lock(&self) -> MutexGuard<'_, Client> {
    self.messages.lock().unwrap_or_else(PoisonError::into_inner)
  }

  /// Sends one part and waits until the monitor has read it, so parts never fill the socket.
  fn send(messages: &Client, kind: u32, part: &[u8]) -> XrfResult<()> {
    messages
      .send_message(kind, part)
      .and_then(|()| messages.ping())
      .map_err(|error| Self::gone(&error))
  }

  fn gone(error: &minidumper::Error) -> XrfError {
    XrfError::internal(format!("the crash monitor is gone: {error}"))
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

  /// Asks for the dump of a crash, or for one that the program asked for as of `subject`. It runs on the crashed thread
  /// or the handler's.
  fn report(crashes: &CrashConnections, context: &CrashContext, subject: u32) -> CrashEventResult {
    let Some(crashes) = crashes.take() else {
      return CrashEventResult::Handled(false);
    };
    let is_asked: bool = Self::is_asked(context);
    let told = if is_asked {
      Ok(())
    } else {
      crashes.send_message(CrashMessage::CAUSE, CrashCause::of_context(context).to_bytes())
    };
    // The monitor may read a crash before an earlier message, so the cause's receipt is waited for. It also tells a
    // gone monitor at once, which a request for a dump does not on macOS.
    let is_dumped: bool = told
      .and_then(|()| crashes.ping())
      .and_then(|()| {
        if is_asked && subject != Self::ASKING_THREAD {
          crashes.request_dump(&Self::create_context_of(subject, context))
        } else {
          crashes.request_dump(context)
        }
      })
      .is_ok();

    #[cfg(target_os = "macos")]
    if is_dumped {
      // Waits for a dump that outlasts the request's 5 s. The monitor closes the connection once the dump has ended.
      let _ = crashes.ping();

      if Self::is_fatal(context) {
        // `crash-handler` would now free memory and take a lock while every other thread is suspended, perhaps holding
        // the one it needs, so the process would never end.
        Process::terminate_current(Self::CRASH_CODE);
      }
    }

    CrashEventResult::Handled(is_dumped && !Self::is_left_to_runtime(context))
  }

  /// Returns whether the process cannot go on after the crash. It may after a guarded resource or a resource limit, and
  /// an abort ends it by itself.
  #[cfg(target_os = "macos")]
  fn is_fatal(context: &CrashContext) -> bool {
    const BAD_ACCESS: u32 = 1;
    const BAD_INSTRUCTION: u32 = 2;
    const ARITHMETIC: u32 = 3;
    const BREAKPOINT: u32 = 6;

    context
      .exception
      .is_some_and(|exception| [BAD_ACCESS, BAD_INSTRUCTION, ARITHMETIC, BREAKPOINT].contains(&exception.kind))
  }

  /// Creates the context of a dump as of `thread` from the `context` of the thread that asks.
  fn create_context_of(thread: u32, context: &CrashContext) -> CrashContext {
    #[cfg(windows)]
    let created: CrashContext = CrashContext {
      // The registers there are the asking thread's.
      exception_pointers: std::ptr::null(),
      exception_code: context.exception_code,
      process_id: context.process_id,
      thread_id: thread,
    };
    #[cfg(target_os = "macos")]
    let created: CrashContext = CrashContext {
      task: context.task,
      thread,
      handler_thread: context.handler_thread,
      exception: None,
    };

    created
  }

  /// Returns whether the program asked for the dump, so nothing crashed.
  fn is_asked(context: &CrashContext) -> bool {
    #[cfg(windows)]
    let is_asked: bool = context.exception_code == crash_handler::ExceptionCode::User as i32;
    #[cfg(target_os = "macos")]
    let is_asked: bool = context.exception.is_none();

    is_asked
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
