use std::io;
use std::path::PathBuf;

use crate::platform::{PlatformExit, PlatformProcess, PlatformStreams, ProcessImage};
use crate::process_memory::ProcessMemory;

/// Process of this machine, named by its id.
///
/// The system reuses the id of an exited process, so an id kept for long may name another program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Process {
  id: u32,
}

impl Process {
  /// Creates a reference to process `id`, which need not run.
  pub const fn new(id: u32) -> Self {
    Self { id }
  }

  /// Returns the calling process.
  pub fn current() -> Self {
    Self::new(std::process::id())
  }

  /// Reads the memory of the process.
  ///
  /// # Errors
  ///
  /// Returns `ErrorKind::NotFound` when no process of that id runs, `ErrorKind::Unsupported` on Linux, and otherwise
  /// the system's reason, as for another user's process.
  pub fn read_memory(self) -> io::Result<ProcessMemory> {
    PlatformProcess::read_memory(self.id)?
      .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("no process {} runs", self.id)))
  }

  /// Returns the path of the executable the process runs, or `None` when no process of that id runs.
  ///
  /// # Errors
  ///
  /// Returns the system's reason when it does not tell, as for another user's process.
  pub fn find_executable(self) -> io::Result<Option<PathBuf>> {
    PlatformProcess::find_executable(self.id)
  }

  /// Returns the address the calling process's executable was loaded at, which each run picks anew.
  ///
  /// A code address less this one is the same in every run of a build, so symbols of that build name it.
  pub fn get_current_load_address() -> usize {
    ProcessImage::get_load_address()
  }

  /// Keeps the calling process's standard streams from the processes it starts later.
  ///
  /// A process started on Windows holds them even when it is given streams of its own, so a reader of a pipe would wait
  /// for that process too. A later start that asks to inherit a stream still gets it.
  pub fn withhold_streams() {
    PlatformStreams::withhold();
  }

  /// Returns whether a debugger follows the calling process.
  #[cfg(target_os = "macos")]
  pub fn is_current_traced() -> bool {
    PlatformProcess::is_current_traced()
  }

  /// Ends the calling process at once with exit `code`, running no destructor and no exit handler.
  ///
  /// It is for a process whose threads are stuck: `std::process::exit` can wait on them forever. Flush the log first.
  pub fn terminate_current(code: u8) -> ! {
    PlatformExit::terminate(code)
  }
}
