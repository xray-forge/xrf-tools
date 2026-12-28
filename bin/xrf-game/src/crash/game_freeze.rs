use std::fmt;

use serde::{Deserialize, Serialize};

use crate::crash::game_freeze_end::GameFreezeEnd;
use crate::crash::game_frozen_thread::GameFrozenThread;

/// Freeze of a run, found when a thread stayed in one turn of its work for too long. It formats as sentences.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameFreeze {
  /// Threads that stood still, the longest first: the others may wait for it.
  pub threads: Vec<GameFrozenThread>,
  /// End of the freeze; `None` while it lasts.
  pub end: Option<GameFreezeEnd>,
}

impl GameFreeze {
  /// Adds the threads that stand still `now`. One that stood still before stays, as the freeze may be its doing.
  pub(crate) fn add(&mut self, now: Self) {
    self
      .threads
      .retain(|thread| now.threads.iter().all(|other| other.name != thread.name));
    self.threads.extend(now.threads);
    self.threads.sort_by_key(|thread| std::cmp::Reverse(thread.seconds));
  }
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
      Some(GameFreezeEnd::Unexplained) => write!(formatter, " The process ended before it was seen to go on."),
      None => Ok(()),
    }
  }
}
