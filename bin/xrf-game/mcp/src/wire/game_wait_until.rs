use serde::{Deserialize, Serialize};

/// What a wait waits for, named by its `goal`: the loop to publish a tick, or a number of ticks from the latest, or a
/// number of game seconds to pass, or a log record holding a text, logged after the game took the request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "goal", rename_all = "snake_case")]
pub enum GameWaitUntil {
  /// The loop's latest frame at `tick` or past it.
  Tick { tick: u64 },
  /// `ticks` ticks past the latest frame as the game takes the request.
  Ticks { ticks: u64 },
  /// `seconds` of game time past the latest frame's as the game takes the request, the day's wrap aside.
  GameSeconds { seconds: f64 },
  /// A record whose message or target holds `text`, as written, among those the logger takes at its levels.
  Log { text: String },
}

impl GameWaitUntil {
  /// The longest text a log wait may look for, in characters, as `game_log`'s `match` takes.
  pub const LONGEST_TEXT: usize = 200;

  /// Why the goal cannot be waited for, none where it can: a span of game seconds that is no number at or above 0, or
  /// a log text that is empty or longer than [`Self::LONGEST_TEXT`].
  pub fn check(&self) -> Option<String> {
    match self {
      Self::GameSeconds { seconds } if !seconds.is_finite() || *seconds < 0.0 => Some(format!(
        "{seconds} is no span of game seconds: give a number at or above 0"
      )),
      Self::Log { text } if text.is_empty() => Some(String::from("a log wait needs a text to look for")),
      Self::Log { text } if text.chars().count() > Self::LONGEST_TEXT => Some(format!(
        "a log wait's text is {} characters long, past the {} it may be",
        text.chars().count(),
        Self::LONGEST_TEXT
      )),
      _ => None,
    }
  }
}
