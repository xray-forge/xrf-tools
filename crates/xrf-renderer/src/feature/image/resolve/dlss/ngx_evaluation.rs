use std::fmt::Display;
use std::sync::{Mutex, PoisonError};

/// First refusal of a DLSS feature's evaluation since the last check, recorded while the frame graph runs.
///
/// Once NGX refuses at run time it refuses every later frame, and running out of GPU memory needs a cheaper resolve, so
/// the prepare falls back to the next resolve in both cases.
#[derive(Default)]
pub(crate) struct NgxEvaluation {
  refusal: Mutex<Option<String>>,
}

impl NgxEvaluation {
  /// Returns the result of a successful evaluation, or records its refusal unless one is already recorded.
  pub(crate) fn keep<T, E: Display>(&self, evaluated: Result<T, E>) -> Option<T> {
    evaluated
      .map_err(|error| {
        self
          .refusal
          .lock()
          .unwrap_or_else(PoisonError::into_inner)
          .get_or_insert_with(|| error.to_string());
      })
      .ok()
  }

  /// Takes the first refusal since the last call.
  pub(crate) fn take_refusal(&mut self) -> Option<String> {
    self.refusal.get_mut().unwrap_or_else(PoisonError::into_inner).take()
  }
}
