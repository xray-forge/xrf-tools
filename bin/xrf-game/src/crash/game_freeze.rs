use std::fmt;

use serde::{Deserialize, Serialize};

use crate::crash::game_freeze_end::GameFreezeEnd;
use crate::crash::game_frozen_thread::GameFrozenThread;

/// Freeze of a run, found when a thread stayed in one turn of its work for too long. It formats as sentences.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameFreeze {
  /// Threads that stood still as the freeze was found, the longest first: the others may wait for it.
  pub threads: Vec<GameFrozenThread>,
  /// End of the freeze; `None` while it lasts.
  pub end: Option<GameFreezeEnd>,
}

impl fmt::Display for GameFreeze {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "The game froze. Threads that stood still: ")?;

    for (index, thread) in self.threads.iter().enumerate() {
      write!(formatter, "{}{thread}", if index > 0 { ", " } else { "" })?;
    }

    write!(formatter, ".")?;

    match self.end {
      Some(GameFreezeEnd::Recovered { seconds }) => write!(formatter, " It went on after {seconds} s."),
      Some(GameFreezeEnd::Ended) => write!(formatter, " It went on, and ended well at once."),
      Some(GameFreezeEnd::Crashed) => write!(formatter, " It then crashed, which has a report of its own."),
      Some(GameFreezeEnd::Killed) => write!(formatter, " It was ended from outside before it went on."),
      None => Ok(()),
    }
  }
}
