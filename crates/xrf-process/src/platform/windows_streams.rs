#![expect(unsafe_code, reason = "marks the standard handles through Win32")]

use std::io;
use std::os::windows::io::{AsRawHandle, RawHandle};

use windows::Win32::Foundation::{HANDLE, HANDLE_FLAG_INHERIT, HANDLE_FLAGS, SetHandleInformation};

/// Standard streams of the calling process, which every process started on Windows inherits while they are marked so.
pub(crate) struct PlatformStreams;

impl PlatformStreams {
  pub(crate) fn withhold() {
    let streams: [RawHandle; 3] = [
      io::stdin().as_raw_handle(),
      io::stdout().as_raw_handle(),
      io::stderr().as_raw_handle(),
    ];

    for stream in streams.into_iter().filter(|stream| !stream.is_null()) {
      // SAFETY: the call reads no memory, and refuses a handle that is not open.
      let _ = unsafe { SetHandleInformation(HANDLE(stream), HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)) };
    }
  }
}
