use std::panic;
use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;

use crate::crash_cause::CrashCause;
use crate::crash_client::CrashClient;
use crate::crash_monitor::CrashMonitor;
use crate::crash_monitor_handler::CrashMonitorHandler;
use crate::deliberate_crash::DeliberateCrash;
use crate::tests::crash_end::CrashEnd;

/// Program and the monitor it starts, each an ignored test in a process of its own.
pub(super) struct CrashChild;

impl CrashChild {
  const NAME: &'static str = "xrf-crash-test";
  const DIRECTORY: &'static str = "XRF_CRASH_TEST_DIRECTORY";
  const END: &'static str = "XRF_CRASH_TEST_END";

  /// Time the monitor has to end after the program, far more than it takes.
  const MONITOR_LIMIT: Duration = Duration::from_secs(20);

  /// Longer than one message holds.
  pub(super) const CONTEXT_SIZE: usize = 10_000;

  /// Runs the program in `directory` until it ends by `end`, and its monitor until it ends too.
  pub(super) fn run(directory: &Path, end: CrashEnd) {
    let mut program: Child = Self::command("runs_the_program")
      .env(Self::DIRECTORY, directory)
      .env(Self::END, format!("{end:?}"))
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .expect("the program starts");
    let socket: PathBuf = CrashClient::get_socket(Self::NAME, program.id());

    assert_eq!(
      program.wait().expect("the program ends").success(),
      !matches!(end, CrashEnd::Crash(_)),
      "a program that crashes says so to whoever started it"
    );

    let deadline: Instant = Instant::now() + Self::MONITOR_LIMIT;

    // The monitor removes its socket as it ends.
    while xrf_fs::symlink_metadata(&socket).is_ok() {
      assert!(Instant::now() < deadline, "the monitor outlives the program");
      thread::sleep(Duration::from_millis(5));
    }
  }

  fn command(test: &str) -> Command {
    let mut command: Command = Command::new(std::env::current_exe().expect("this executable"));

    command.args([
      "--ignored",
      "--exact",
      "--test-threads=1",
      &format!("tests::crash_child::{test}"),
    ]);

    command
  }

  fn read_directory() -> Option<PathBuf> {
    std::env::var_os(Self::DIRECTORY).map(PathBuf::from)
  }

  /// Returns the file the program asks its own dump to be written to.
  pub(super) fn get_asked_dump(directory: &Path) -> PathBuf {
    directory.join("asked").join("crash.dmp")
  }
}

struct Files {
  directory: PathBuf,
}

impl CrashMonitorHandler for Files {
  fn take_context(&self, context: Vec<u8>) {
    xrf_fs::write(self.directory.join("context"), context).expect("the context is written");
  }

  fn place_dump(&self) -> XrfResult<PathBuf> {
    Ok(self.directory.join("native").join("crash.dmp"))
  }

  fn report_crash(&self, cause: Option<CrashCause>, dump: XrfResult<PathBuf>) {
    let cause: String = cause.map(|cause| cause.to_string()).unwrap_or_default();

    dump.expect("the dump is written");
    xrf_fs::write(self.directory.join("cause"), cause).expect("the cause is written");
  }
}

#[test]
#[ignore = "run by the crash tests as a process of its own"]
fn runs_the_monitor() {
  let Some(directory) = CrashChild::read_directory() else {
    return;
  };
  // The test harness takes the socket for the name of one more test, which it does not find.
  let socket: PathBuf = std::env::args_os().next_back().expect("the socket").into();

  CrashMonitor::run(&socket, Files { directory }).expect("the monitor runs");
}

#[test]
#[ignore = "run by the crash tests as a process of its own"]
fn runs_the_program() {
  let Some(directory) = CrashChild::read_directory() else {
    return;
  };
  let client: CrashClient =
    CrashClient::start(CrashChild::NAME, CrashChild::command("runs_the_monitor")).expect("the monitor answers");
  let asked: PathBuf = CrashChild::get_asked_dump(&directory);
  let end: String = std::env::var(CrashChild::END).expect("the way to end");

  client.send_context(b"replaced").expect("the first context is sent");
  client
    .send_context(&vec![b'x'; CrashChild::CONTEXT_SIZE])
    .expect("the context is sent");

  match CrashEnd::find(&end) {
    CrashEnd::Exit => {}
    CrashEnd::Dump => {
      client.request_dump(&asked).expect("the dump is written");
      client.request_dump(&asked).expect_err("a process gets one dump");
    }
    CrashEnd::FailedDump => {
      xrf_fs::write(directory.join("asked"), "a file in the directory's place").expect("the file is written");
      client.request_dump(&asked).expect_err("the dump has no place");
    }
    // As in a release build, which aborts once the hooks have run.
    CrashEnd::Crash(DeliberateCrash::Panic) => {
      panic::set_hook(Box::new(move |_| {
        client.request_dump(&asked).expect("the dump is written");
        process::abort();
      }));
      DeliberateCrash::Panic.crash()
    }
    CrashEnd::Crash(crash) => crash.crash(),
  }
}
