#[cfg(any(windows, target_os = "macos"))]
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use crate::process::Process;
#[cfg(any(windows, target_os = "macos"))]
use crate::process_memory::ProcessMemory;

#[test]
fn finds_the_executable_of_a_running_process() {
  let found: PathBuf = Process::current()
    .find_executable()
    .expect("the system answers for the process itself")
    .expect("this process runs");

  assert_eq!(
    found.file_name(),
    std::env::current_exe().expect("this executable").file_name()
  );
}

#[cfg(target_os = "macos")]
#[test]
fn knows_a_process_without_a_debugger() {
  assert!(!Process::is_current_traced());
}

#[test]
fn knows_a_process_that_exited_as_not_running() {
  // Kept until the end: Windows then still opens the exited process, and gives its id to no other.
  let mut exited: Child = Command::new(std::env::current_exe().expect("this executable"))
    .arg("--list")
    .stdout(Stdio::null())
    .spawn()
    .expect("a child process");

  exited.wait().expect("the child to exit");

  let process: Process = Process::new(exited.id());

  assert_eq!(process.find_executable().expect("the system knows it exited"), None);
  #[cfg(any(windows, target_os = "macos"))]
  assert_eq!(
    process.read_memory().expect_err("no memory is left").kind(),
    ErrorKind::NotFound
  );
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn reads_the_memory_of_the_running_process() {
  /// Bytes that even the smallest process exceeds.
  const FLOOR: u64 = 64 * 1024;

  let memory: ProcessMemory = Process::current()
    .read_memory()
    .expect("the system answers for the process itself");

  assert!(memory.committed > FLOOR, "{memory:?}");
  assert!(memory.working_set > FLOOR, "{memory:?}");

  // Older Windows and macOS report no private working set.
  if let Some(private_working_set) = memory.private_working_set {
    assert!(private_working_set > FLOOR, "{memory:?}");
    assert!(private_working_set <= memory.working_set, "{memory:?}");
  }
}

#[cfg(any(windows, target_os = "macos"))]
#[test]
fn reads_committed_memory_which_grows_with_what_the_process_writes() {
  const WRITTEN: usize = 64 * 1024 * 1024;

  let before: ProcessMemory = Process::current().read_memory().expect("the first read");
  let written: Vec<u8> = std::hint::black_box(vec![1; WRITTEN]);
  let after: ProcessMemory = Process::current().read_memory().expect("the second read");

  // Half of it, because other tests of this process free memory meanwhile.
  assert!(
    after.committed > before.committed + WRITTEN as u64 / 2,
    "{before:?}, then {after:?}"
  );
  drop(written);
}

#[test]
fn reads_no_memory_of_an_id_no_process_has() {
  assert!(Process::new(u32::MAX - 2).read_memory().is_err());
}

#[test]
fn tells_where_the_executable_was_loaded() {
  let address: usize = Process::get_current_load_address();
  let function: usize = (tells_where_the_executable_was_loaded as fn() as *const ()).addr();
  let file: u64 = std::env::current_exe()
    .and_then(|file| file.metadata())
    .expect("the test's own file")
    .len();

  assert_eq!(address % 4_096, 0, "an image starts a page: {address:#x}");
  assert!(address < function, "{address:#x} {function:#x}");
  assert!(((function - address) as u64) < file, "{address:#x} {function:#x}");
}
