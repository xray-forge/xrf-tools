use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use xrf_crash::{CrashCause, CrashClient, CrashMonitor, CrashMonitorHandler, DeliberateCrash};
use xrf_error::XrfResult;
use xrf_job::SystemThreadId;

use crate::tests::dump_subject::DumpSubject;

/// Program and the monitor it starts, each an ignored test in a process of its own.
pub(super) struct CrashChild;

impl CrashChild {
  const NAME: &'static str = "xrf-minidump-test";
  const DUMP: &'static str = "XRF_MINIDUMP_TEST_DUMP";
  const SUBJECT: &'static str = "XRF_MINIDUMP_TEST_SUBJECT";

  /// Name of the thread that the dump is of.
  pub(super) const THREAD: &'static str = "failing";

  /// Time the monitor has to write the dump, far more than it takes.
  const LIMIT: Duration = Duration::from_secs(20);

  /// Runs a program whose dump is of `subject`, and returns its dump's file.
  pub(super) fn dump(subject: DumpSubject) -> PathBuf {
    let dump: PathBuf = std::env::temp_dir().join(format!("xrf-minidump-{}-{subject:?}.dmp", std::process::id()));
    let mut program: Child = Self::command("runs_the_program")
      .env(Self::DUMP, &dump)
      .env(Self::SUBJECT, format!("{subject:?}"))
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .expect("the program starts");

    assert_eq!(
      program.wait().expect("the program ends").success(),
      subject != DumpSubject::Crashed
    );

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
  fn fail(client: &Arc<CrashClient>, subject: DumpSubject) {
    match subject {
      DumpSubject::Crashed => DeliberateCrash::Memory.crash(),
      DumpSubject::Asking => client.request_dump().expect("the monitor dumps the program"),
      DumpSubject::Stuck => Self::wait_for_the_dump(client),
    }

    // Keeps the calls above from being the function's last, which would leave it off the stack.
    std::hint::black_box(client);
  }

  /// Stands still until another thread has had this one dumped.
  #[inline(never)]
  fn wait_for_the_dump(client: &Arc<CrashClient>) {
    let (dumped, end): (Sender<()>, Receiver<()>) = mpsc::channel();
    let stuck: SystemThreadId = SystemThreadId::of_current();
    let client: Arc<CrashClient> = Arc::clone(client);

    thread::spawn(move || {
      client.request_dump_of(stuck.0).expect("the monitor dumps the program");
      dumped.send(()).expect("the thread waits");
    });

    end.recv().expect("the dump ends");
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

  fn report_crash(&self, _cause: CrashCause) {}

  fn place_dump(&self, _is_crash: bool) -> XrfResult<PathBuf> {
    Ok(self.get_unfinished())
  }

  fn take_dump(&self, dump: XrfResult<PathBuf>) {
    dump.expect("the dump is written");
    xrf_fs::rename(self.get_unfinished(), &self.file).expect("the dump is named");
  }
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

  let subject: DumpSubject = DumpSubject::find(&std::env::var(CrashChild::SUBJECT).expect("the dump's subject"));
  let client: Arc<CrashClient> = Arc::new(
    CrashClient::start(CrashChild::NAME, CrashChild::command("runs_the_monitor")).expect("the monitor answers"),
  );

  thread::Builder::new()
    .name(CrashChild::THREAD.to_owned())
    .spawn(move || CrashChild::fail(&client, subject))
    .expect("the thread starts")
    .join()
    .expect("the thread ends");
}
