use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::wire::game_request_kind::GameRequestKind;
use crate::wire::game_wait_until::GameWaitUntil;

/// A wait the game is asked: its goal's `goal` and arguments, how long it may wait, and a console line to run once
/// it is armed, so what the line logs or steps can meet the goal while the bridge holds its one request line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameWaitRequest {
  /// The goal, named by its `goal`, with its arguments.
  #[serde(flatten)]
  pub until: GameWaitUntil,
  /// How long the game waits, [`Self::DEFAULT_TIMEOUT_MS`] unless given, [`Self::MOST_TIMEOUT_MS`] at most.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub timeout_ms: Option<u64>,
  /// A line run in the game's console once the wait is armed, as a `console` request runs one, held to its bound
  /// ([`GameRequestKind::MOST_LINE_CHARS`]).
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub console: Option<String>,
}

impl GameWaitRequest {
  /// How long the game waits for a goal unless the request says otherwise, in milliseconds.
  pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;

  /// The longest a wait may be asked to last, in milliseconds: the bridge holds its one request line meanwhile.
  pub const MOST_TIMEOUT_MS: u64 = 120_000;

  /// How long the game waits.
  pub fn get_timeout(&self) -> Duration {
    Duration::from_millis(self.timeout_ms.unwrap_or(Self::DEFAULT_TIMEOUT_MS))
  }

  /// Why the wait cannot be taken, none where it can: its goal out of bounds (`GameWaitUntil::check`), its console line
  /// too long (`GameRequestKind::check_line`), or a timeout past [`Self::MOST_TIMEOUT_MS`].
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
