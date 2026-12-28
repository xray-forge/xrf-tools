#![expect(unsafe_code, reason = "asks libproc about a process")]

use std::ffi::OsString;
use std::io;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use crate::process_memory::ProcessMemory;

/// Processes as macOS describes them through libproc.
pub(crate) struct PlatformProcess;

impl PlatformProcess {
  /// Longest executable path the system returns, in bytes.
  const LONGEST_PATH: usize = libc::PROC_PIDPATHINFO_MAXSIZE as usize;

  pub(crate) fn read_memory(id: u32) -> io::Result<Option<ProcessMemory>> {
    // The system's ids are signed, so a larger one names no process.
    let Ok(id) = libc::c_int::try_from(id) else {
      return Ok(None);
    };
    let mut usage: MaybeUninit<libc::rusage_info_v0> = MaybeUninit::zeroed();

    // SAFETY: `usage` is live and writable, and of the layout the version passed names, which the call writes no
    // further than.
    let status: libc::c_int = unsafe {
      libc::proc_pid_rusage(
        id,
        libc::RUSAGE_INFO_V0,
        usage.as_mut_ptr().cast::<libc::rusage_info_t>(),
      )
    };

    if status != 0 {
      return Self::answer_failure(io::Error::last_os_error());
    }

    // SAFETY: every field is an integer or bytes, for which both the initial zeros and any written value are valid.
    let usage: libc::rusage_info_v0 = unsafe { usage.assume_init() };

    Ok(Some(ProcessMemory {
      committed: usage.ri_phys_footprint,
      working_set: usage.ri_resident_size,
      private_working_set: None,
    }))
  }

  pub(crate) fn find_executable(id: u32) -> io::Result<Option<PathBuf>> {
    let Ok(id) = libc::c_int::try_from(id) else {
      return Ok(None);
    };
    let mut path: Vec<u8> = vec![0; Self::LONGEST_PATH];

    // SAFETY: `path` holds the byte count passed, which the call writes no further than, answering how many it wrote.
    let length: libc::c_int = unsafe {
      libc::proc_pidpath(
        id,
        path.as_mut_ptr().cast(),
        u32::try_from(path.len()).unwrap_or(u32::MAX),
      )
    };

    if length > 0 {
      path.truncate(usize::try_from(length).unwrap_or(0));

      return Ok(Some(PathBuf::from(OsString::from_vec(path))));
    }

    Self::answer_failure(io::Error::last_os_error())
  }

  /// Answers a failed call: `None` when the system knows no such process, and the failure otherwise.
  fn answer_failure<T>(error: io::Error) -> io::Result<Option<T>> {
    if error.raw_os_error() == Some(libc::ESRCH) {
      return Ok(None);
    }

    Err(error)
  }
}
