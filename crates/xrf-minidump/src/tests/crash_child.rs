use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use xrf_crash::{CrashCause, CrashClient, CrashMonitor, CrashMonitorHandler, DeliberateCrash};
use xrf_error::XrfResult;

/// Program and the monitor it starts, each an ignored test in a process of its own.
pub(super) struct CrashChild;

impl CrashChild {
  const NAME: &'static str = "xrf-minidump-test";
  const DUMP: &'static str = "XRF_MINIDUMP_TEST_DUMP";
  const IS_ASKED: &'static str = "XRF_MINIDUMP_TEST_IS_ASKED";

  /// Name of the thread that crashes.
  pub(super) const THREAD: &'static str = "crashing";

  /// Time the monitor has to write the dump, far more than it takes.
  const LIMIT: Duration = Duration::from_secs(20);

  /// Runs a program that crashes, or asks for its dump, and returns its dump's file.
  pub(super) fn dump(name: &str, is_asked: bool) -> PathBuf {
    let dump: PathBuf = std::env::temp_dir().join(format!("xrf-minidump-{}-{name}.dmp", std::process::id()));
    let mut program: Child = Self::command("runs_the_program")
      .env(Self::DUMP, &dump)
      .env(Self::IS_ASKED, is_asked.to_string())
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .expect("the program starts");

    assert_eq!(program.wait().expect("the program ends").success(), is_asked);

    let deadline: Instant = Instant::now() + Self::LIMIT;

    // The monitor names the dump only once it is whole.
    while !dump.is_file() {
      assert!(Instant::now() < deadline, "the monitor writes no dump");
      thread::sleep(Duration::from_millis(5));
    }

    dump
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

  fn find_dump() -> Option<PathBuf> {
    std::env::var_os(Self::DUMP).map(PathBuf::from)
  }

  /// Fails on the line the tests look for.
  #[inline(never)]
  fn fail(client: &CrashClient, is_asked: bool) {
    if is_asked {
      client.request_dump().expect("the monitor dumps the program");
    } else {
      DeliberateCrash::Memory.crash();
    }

    // Keeps the calls above from being the function's last, which would leave it off the stack.
    std::hint::black_box(client);
  }
}

struct Dump {
  file: PathBuf,
}

impl Dump {
  fn get_unfinished(&self) -> PathBuf {
    self.file.with_extension("part")
  }
}

impl CrashMonitorHandler for Dump {
  fn take_message(&self, _message: Vec<u8>) {}

  fn place_dump(&self) -> XrfResult<PathBuf> {
    Ok(self.get_unfinished())
  }

  fn take_dump(&self, dump: XrfResult<PathBuf>) {
    dump.expect("the dump is written");
    xrf_fs::rename(self.get_unfinished(), &self.file).expect("the dump is named");
  }

  fn report_crash(&self, _cause: CrashCause) {}
}

pub(super) fn remove(dump: &Path) {
  let _ = xrf_fs::remove_file(dump);
}

#[test]
#[ignore = "run by the crash tests as a process of its own"]
fn runs_the_monitor() {
  let Some(file) = CrashChild::find_dump() else {
    return;
  };
  // The test harness takes the socket for the name of one more test, which it does not find.
  let socket: PathBuf = std::env::args_os().next_back().expect("the socket").into();

  CrashMonitor::run(&socket, Arc::new(Dump { file })).expect("the monitor runs");
}

#[test]
#[ignore = "run by the crash tests as a process of its own"]
fn runs_the_program() {
  if CrashChild::find_dump().is_none() {
    return;
  }

  let is_asked: bool = std::env::var(CrashChild::IS_ASKED).is_ok_and(|is_asked| is_asked == "true");
  let client: CrashClient =
    CrashClient::start(CrashChild::NAME, CrashChild::command("runs_the_monitor")).expect("the monitor answers");

  thread::Builder::new()
    .name(CrashChild::THREAD.to_owned())
    .spawn(move || CrashChild::fail(&client, is_asked))
    .expect("the thread starts")
    .join()
    .expect("the thread ends");
}
