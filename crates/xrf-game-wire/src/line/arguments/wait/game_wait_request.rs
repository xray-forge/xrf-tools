use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::line::arguments::wait::game_wait_until::GameWaitUntil;
use crate::line::game_request_kind::GameRequestKind;

/// Wait request: goal, timeout, and a console line run once armed, so its effects can meet the goal within one request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameWaitRequest {
  /// Goal, named by `goal`, with its arguments.
  #[serde(flatten)]
  pub until: GameWaitUntil,
  /// Timeout, [`Self::DEFAULT_TIMEOUT_MS`] by default, at most [`Self::MOST_TIMEOUT_MS`].
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub timeout_ms: Option<u64>,
  /// Console line run once armed, bounded by [`GameRequestKind::MOST_LINE_CHARS`].
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub console: Option<String>,
}

impl GameWaitRequest {
  /// Default timeout in milliseconds.
  pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

  /// Maximum timeout in milliseconds; the bridge holds its request line meanwhile.
  pub const MOST_TIMEOUT_MS: u64 = 120_000;

  /// Returns the timeout.
  pub fn get_timeout(&self) -> Duration {
    Duration::from_millis(self.timeout_ms.unwrap_or(Self::DEFAULT_TIMEOUT_MS))
  }

  /// Returns why the wait cannot be taken: an invalid goal (`GameWaitUntil::check`), console line
  /// (`GameRequestKind::check_line`) or timeout past [`Self::MOST_TIMEOUT_MS`]. `None` when valid.
  pub fn check(&self) -> Option<String> {
    if let Some(reason) = self.until.check() {
      return Some(reason);
    }

    if let Some(reason) = self.console.as_deref().and_then(GameRequestKind::check_line) {
      return Some(reason);
    }

    self
      .timeout_ms
      .filter(|timeout| *timeout > Self::MOST_TIMEOUT_MS)
      .map(|timeout| {
        format!(
          "a wait of {timeout} ms is longer than the {} ms one may last",
          Self::MOST_TIMEOUT_MS
        )
      })
  }
}
