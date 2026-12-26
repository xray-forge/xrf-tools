use serde::{Deserialize, Serialize};

use crate::line::arguments::wait::game_wait_flow::GameWaitFlow;

/// Goal of a wait, named by `goal`: a stage of the game's flow, a tick, a number of ticks, a span of game time, a log
/// record, or a level loaded or active.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "goal", rename_all = "snake_case")]
pub enum GameWaitUntil {
  /// Flow at the stage `flow`: the menu, a load or a running game.
  Flow { flow: GameWaitFlow },
  /// Loop at or past `tick`, by its latest frame.
  Tick { tick: u64 },
  /// `ticks` ticks after the latest frame at request time.
  Ticks { ticks: u64 },
  /// `seconds` of game time after the latest frame at request time, counted across midnight.
  GameSeconds { seconds: f64 },
  /// Log record after the request whose message or target contains `text`, among the levels the logger takes.
  Log { text: String },
  /// Level `level`, in any case, shown or kept loaded beside the shown one, with all its parts resident and settled.
  LevelLoaded { level: String },
  /// Level `level`, in any case, shown with all its parts resident and settled.
  LevelActive { level: String },
}

impl GameWaitUntil {
  /// Maximum length in characters of a log text, as for `game_log`'s `match`, and of a level name.
  pub const LONGEST_TEXT: usize = 200;

  /// Returns the reason the goal is invalid: negative or non-finite game seconds, or an empty or overlong log text or
  /// level name. `None` when valid.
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
      Self::LevelLoaded { level } | Self::LevelActive { level } if level.is_empty() => {
        Some(String::from("a level wait needs the level's name"))
      }
      Self::LevelLoaded { level } | Self::LevelActive { level } if level.chars().count() > Self::LONGEST_TEXT => {
        Some(format!(
          "a level wait's name is {} characters long, past the {} it may be",
          level.chars().count(),
          Self::LONGEST_TEXT
        ))
      }
      _ => None,
    }
  }
}
