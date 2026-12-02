use std::cell::Cell;
use std::fmt;

use log::{Level, Metadata};

use crate::levels::log_levels::LogLevels;

/// Message that makes `levels` decide its own record while being written, noting the result in `inner`; it writes
/// `needle`.
pub(crate) struct LogDeciding<'a> {
  pub levels: &'a LogLevels,
  pub inner: &'a Cell<Option<bool>>,
}

impl fmt::Display for LogDeciding<'_> {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.inner.set(Some(
      self.levels.enabled(
        &Metadata::builder()
          .target("xrf_game::inner")
          .level(Level::Debug)
          .build(),
      ),
    ));

    formatter.write_str("needle")
  }
}
