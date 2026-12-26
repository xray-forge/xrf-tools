use std::cell::Cell;
use std::io::{Error as IoError, ErrorKind};

thread_local! {
  /// Set per thread, so parallel tests cannot arm each other's failure.
  static NEXT_WRITE_FAILS: Cell<bool> = const { Cell::new(false) };
  /// Publishes on this thread that still succeed before one fails; `None` when not armed.
  static PUBLISHES_BEFORE_FAILURE: Cell<Option<u32>> = const { Cell::new(None) };
}

/// Injects staging failures for tests, on the current thread.
pub struct StagingFaults;

impl StagingFaults {
  /// Makes the next staged write on this thread fail with `StorageFull`.
  pub fn fail_next_write() {
    NEXT_WRITE_FAILS.with(|armed| armed.set(true));
  }

  /// Makes a publish on this thread fail with `PermissionDenied`, once `succeeding` more have succeeded.
  pub fn fail_publish_after(succeeding: u32) {
    PUBLISHES_BEFORE_FAILURE.with(|armed| armed.set(Some(succeeding)));
  }

  /// Returns the armed write failure and disarms it.
  pub(crate) fn take_write_failure() -> Option<IoError> {
    NEXT_WRITE_FAILS
      .with(|armed| armed.replace(false))
      .then(|| IoError::new(ErrorKind::StorageFull, "Injected staging failure"))
  }

  /// Counts down one publish, returning the failure once the count runs out.
  pub(crate) fn take_publish_failure() -> Option<IoError> {
    PUBLISHES_BEFORE_FAILURE.with(|armed| match armed.get() {
      Some(0) => {
        armed.set(None);

        Some(IoError::new(ErrorKind::PermissionDenied, "Injected publish failure"))
      }
      Some(remaining) => {
        armed.set(Some(remaining - 1));

        None
      }
      None => None,
    })
  }
}
