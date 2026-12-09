use serde::{Deserialize, Serialize};

use crate::line::arguments::wait::game_wait_flow::GameWaitFlow;

/// Wait goal, named by `goal`: a tick, a tick count, game seconds, a log record containing a text logged after the
/// request, or the game's flow reaching a stage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "goal", rename_all = "snake_case")]
pub enum GameWaitUntil {
  /// Flow standing at `flow`: the menu, a load, or a game played.
  Flow { flow: GameWaitFlow },
  /// Latest loop frame at or past `tick`.
  Tick { tick: u64 },
  /// `ticks` ticks past the latest frame at request time.
  Ticks { ticks: u64 },
  /// `seconds` of game time past the latest frame at request time, ignoring the day wrap.
  GameSeconds { seconds: f64 },
  /// Record whose message or target contains `text`, among levels the logger takes.
  Log { text: String },
}

impl GameWaitUntil {
  /// Maximum log text length in characters, as `game_log` `match` takes.
  pub const LONGEST_TEXT: usize = 200;

  /// Returns why the goal is invalid: negative or non-numeric game seconds, or an empty or overlong log text. `None`
  /// when valid.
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
