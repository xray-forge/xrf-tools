use std::fmt::Display;

use crate::output_kind::OutputKind;

/// Sink of live, user-facing workflow messages.
pub trait Output: Send + Sync {
  fn write(&self, kind: OutputKind, message: &dyn Display);
}
