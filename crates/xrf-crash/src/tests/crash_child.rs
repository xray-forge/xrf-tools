use std::path::{Path, PathBuf};
use std::process::{self, Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::{panic, thread};

use xrf_error::XrfResult;

use crate::crash_cause::CrashCause;
use crate::crash_client::CrashClient;
use crate::crash_monitor::CrashMonitor;
use crate::crash_monitor_handler::CrashMonitorHandler;
use crate::crash_monitor_watchdog::CrashMonitorWatchdog;
use crate::deliberate_crash::DeliberateCrash;
use crate::tests::crash_end::CrashEnd;

/// Program and the monitor it starts, each an ignored test in a process of its own.
pub(super) struct CrashChild;

impl CrashChild {
  const NAME: &'static str = "xrf-crash-test";
  const DIRECTORY: &'static str = "XRF_CRASH_TEST_DIRECTORY";
  const END: &'static str = "XRF_CRASH_TEST_END";

  /// Time the program has to end, far more than it takes.
  const PROGRAM_LIMIT: Duration = Duration::from_secs(60);

  /// Time the monitor has to end after the program, far more than it takes.
  const MONITOR_LIMIT: Duration = Duration::from_secs(20);

  /// Time that the monitor's call may take when it is to hang.
  const HANGING_LIMIT: Duration = Duration::from_secs(1);

  /// Longer than one part holds.
  pub(super) const MESSAGE_SIZE: usize = 10_000;

  /// Message that the monitor's handler never returns from.
  const HANGING: &'static [u8] = b"hang";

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
      Self::wait(&mut program).success(),
      !matches!(end, CrashEnd::Crash(_) | CrashEnd::DumpsAndCrash),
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

  fn is_ending_by(end: CrashEnd) -> bool {
    std::env::var(Self::END).is_ok_and(|text| text == format!("{end:?}"))
  }

  /// Waits for `program` to end, which a broken crash handler would never let it do.
  fn wait(program: &mut Child) -> ExitStatus {
    let deadline: Instant = Instant::now() + Self::PROGRAM_LIMIT;

    loop {
      if let Some(status) = program.try_wait().expect("the program is watched") {
        return status;
      }

      if Instant::now() > deadline {
        let _ = program.kill();

        panic!("the program never ends");
      }

      thread::sleep(Duration::from_millis(5));
    }
  }

  /// Returns the file of the program's dump.
  pub(super) fn get_dump(directory: &Path) -> PathBuf {
    directory.join("dumps").join("crash.dmp")
  }
}

struct Files {
  directory: PathBuf,
}

impl CrashMonitorHandler for Files {
  fn take_message(&self, message: Vec<u8>) {
    if message == CrashChild::HANGING {
      thread::sleep(CrashChild::MONITOR_LIMIT);
    }

    xrf_fs::write(self.directory.join("message"), message).expect("the message is written");
  }

  fn report_crash(&self, cause: CrashCause) {
    xrf_fs::write(self.directory.join("cause"), cause.to_string()).expect("the cause is written");
  }

  fn place_dump(&self, is_crash: bool) -> XrfResult<PathBuf> {
    assert_eq!(
      self.directory.join("cause").exists(),
      is_crash,
      "a crash is reported before its dump"
    );

    Ok(CrashChild::get_dump(&self.directory))
  }

  fn take_dump(&self, dump: XrfResult<PathBuf>) {
    if dump.is_err() {
      xrf_fs::write(self.directory.join("no-dump"), "").expect("the failure is written");
    }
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

  let limit: Duration = if CrashChild::is_ending_by(CrashEnd::HangingMonitor) {
    CrashChild::HANGING_LIMIT
  } else {
    CrashMonitorWatchdog::LIMIT
  };

  CrashMonitor::run_within(limit, &socket, Arc::new(Files { directory })).expect("the monitor runs");
}

#[test]
#[ignore = "run by the crash tests as a process of its own"]
fn runs_the_program() {
  let Some(directory) = CrashChild::read_directory() else {
    return;
  };
  let client: CrashClient =
    CrashClient::start(CrashChild::NAME, CrashChild::command("runs_the_monitor")).expect("the monitor answers");
  let end: String = std::env::var(CrashChild::END).expect("the way to end");

  client.send_message(b"first").expect("the first message is sent");
  client
    .send_message(&vec![b'x'; CrashChild::MESSAGE_SIZE])
    .expect("the long message is sent");

  match CrashEnd::find(&end) {
    CrashEnd::Exit => {}
    CrashEnd::Dump => {
      client.request_dump().expect("the monitor dumps the program");
      client.send_message(b"asked").expect("the monitor still listens");
    }
    CrashEnd::DumpsAndCrash => {
      for _ in 0..CrashClient::ASKED_DUMPS {
        client.request_dump().expect("the monitor dumps the program");
      }

      client.request_dump().expect_err("the last dump is a crash's");
      client.send_message(b"asked").expect("the monitor still listens");
      DeliberateCrash::Memory.crash()
    }
    CrashEnd::FailedDump => {
      xrf_fs::write(directory.join("dumps"), "a file in the directory's place").expect("the file is written");
      client.request_dump().expect("the monitor answers");
      client.send_message(b"failed").expect("the monitor still listens");
    }
    CrashEnd::HangingMonitor => {
      client
        .send_message(CrashChild::HANGING)
        .expect_err("the stuck monitor ends");
      // A monitor that was ended leaves its socket.
      let _ = xrf_fs::remove_file(CrashClient::get_socket(CrashChild::NAME, process::id()));
    }
    // As in a release build, which aborts once the hooks have run.
    CrashEnd::Crash(DeliberateCrash::Panic) => {
      panic::set_hook(Box::new(move |_| {
        client.request_dump().expect("the monitor dumps the program");
        client.send_message(b"panic").expect("the monitor still listens");
        process::abort();
      }));
      DeliberateCrash::Panic.crash()
    }
    CrashEnd::Crash(crash) => crash.crash(),
  }
}
