use std::panic::PanicHookInfo;
use std::{fmt, thread};

use crate::panic::log_backtrace::LogBacktrace;

/// Panic as logged: thread, location, message and backtrace of the panicking code.
#[derive(Clone, Debug)]
pub struct LogPanic {
  thread: String,
  place: String,
  message: String,
  backtrace: LogBacktrace,
}

impl LogPanic {
  /// Prefix of a panic record.
  pub const PREFIX: &'static str = "Panicked on thread ";

  /// Captures the panic `info` on the calling thread, with its backtrace.
  pub fn capture(info: &PanicHookInfo<'_>) -> Self {
    // std drops a thread's handle only after its local data, so a panic in a local value's drop still reads the name.
    // todo: read the name through a call that cannot panic once std has one: code a foreign library runs at a
    // thread's exit, after std dropped the handle, panics here and the process aborts before the record is written.
    let current: thread::Thread = thread::current();

    Self {
      thread: current
        .name()
        .map_or_else(|| format!("unnamed {:?}", current.id()), String::from),
      place: info
        .location()
        .map_or_else(|| String::from("an unknown place"), ToString::to_string),
      message: String::from(info.payload_as_str().unwrap_or("a payload that is no text")),
      backtrace: LogBacktrace::capture(),
    }
  }
}

impl fmt::Display for LogPanic {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{}'{}' at {}: {}\n{}",
      Self::PREFIX,
      self.thread,
      self.place,
      self.message,
      self.backtrace
    )
  }
}
