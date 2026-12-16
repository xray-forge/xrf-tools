use serde::{Deserialize, Serialize};

use crate::line::arguments::read::game_frame_section::GameFrameSection;

/// Read subject answered as JSON, named by `what`, through the developer panel's own read. Omitted counts take the
/// panel's default; counts past bounds are refused (`check`). An argument of another subject is refused as the line is
/// read; a subject taking none is an empty struct variant, since serde lets unknown fields past a unit one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case", deny_unknown_fields)]
pub enum GameReadSubject {
  /// Game status: level, tick, time of day and factor, camera, A-Life counts, replay state and presentation state.
  Status {},
  /// A-Life state, last update, and up to `rows` online objects and squads nearest the player.
  Alife {
    /// Rows of objects and squads, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// Recent A-Life events kept by presentation: up to `rows` after tick `after_tick`, newest first, with counts of
  /// further matches and events dropped since start.
  Events {
    /// Lower tick bound, exclusive, at most [`Self::MOST_TICK`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    after_tick: Option<u64>,
    /// Events listed, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// Registry object by the id `inspect` takes; named apart from the request `id` on the same line.
  Object {
    /// Object id, at most [`Self::MOST_OBJECT_ID`].
    object_id: u64,
  },
  /// Up to `rows` objects on any level whose name, section, class or story id contains `text` ignoring case, or whose
  /// id it is. Actor-level objects come first by distance, then the rest by id, with a count of further matches.
  Find {
    /// Search text: not blank, at most [`Self::MOST_TEXT_CHARS`].
    text: String,
    /// Rows found, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// Latest frame report `sections`, with frame times over the last `seconds`.
  Frame {
    /// Sections, `GameFrameSection::DEFAULT` by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sections: Option<Vec<GameFrameSection>>,
    /// Frame time span in seconds, above 0 and at most [`Self::MOST_SECONDS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seconds: Option<f32>,
  },
  /// Current weather, the view's report of it, and time of day.
  Weather {},
  /// Level sound state and up to `voices` voices, loudest first.
  Sound {
    /// Voices listed, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    voices: Option<u64>,
  },
}

impl GameReadSubject {
  /// Maximum rows per read, four times the panel default.
  pub const MOST_ROWS: u64 = 200;

  /// Maximum frame time span in seconds, the history the game keeps.
  pub const MOST_SECONDS: f32 = 10.0;

  /// Maximum object id: 53 bits, the largest integer JSON clients write exactly.
  pub const MOST_OBJECT_ID: u64 = (1 << 53) - 1;

  /// Maximum events tick: 53 bits, the largest integer JSON clients write exactly.
  pub const MOST_TICK: u64 = (1 << 53) - 1;

  /// Maximum find text length in characters.
  pub const MOST_TEXT_CHARS: usize = 200;

  /// Returns why the read cannot be taken: a count, span, id or tick out of bounds, or a blank or overlong find text.
  /// `None` when valid.
  pub fn check(&self) -> Option<String> {
    match self {
      Self::Alife { rows: Some(rows) } => Self::check_rows("rows", *rows),
      Self::Events { after_tick, rows } => after_tick
        .filter(|tick| *tick > Self::MOST_TICK)
        .map(|tick| format!("{tick} is no tick: a tick is a number of at most 53 bits, as an events read gives it"))
        .or_else(|| rows.and_then(|rows| Self::check_rows("rows", rows))),
      Self::Find { text, rows } => {
        Self::check_text(text).or_else(|| rows.and_then(|rows| Self::check_rows("rows", rows)))
      }
      Self::Sound { voices: Some(voices) } => Self::check_rows("voices", *voices),
      Self::Object { object_id } if *object_id > Self::MOST_OBJECT_ID => Some(format!(
        "{object_id} is no object id: an id is a number of at most 53 bits, as an alife row gives it"
      )),
      Self::Frame {
        seconds: Some(seconds), ..
      } if !(seconds.is_finite() && *seconds > 0.0 && *seconds <= Self::MOST_SECONDS) => Some(format!(
        "{seconds} is no span: give seconds above 0 and at most {}",
        Self::MOST_SECONDS
      )),
      _ => None,
    }
  }

  /// Returns why find `text` is blank or longer than [`Self::MOST_TEXT_CHARS`], if it is.
  fn check_text(text: &str) -> Option<String> {
    if text.trim().is_empty() {
      return Some(String::from(
        "a find needs a text to look for: part of a name, section, class or story id, or an id",
      ));
    }

    let length: usize = text.chars().count();

    (length > Self::MOST_TEXT_CHARS).then(|| {
      format!(
        "a find's text of {length} characters is past the {} it looks for",
        Self::MOST_TEXT_CHARS
      )
    })
  }

  /// Returns why argument `name` with value `count` exceeds [`Self::MOST_ROWS`], if it does.
  fn check_rows(name: &str, count: u64) -> Option<String> {
    (count > Self::MOST_ROWS).then(|| format!("'{name}' {count} is past the {} a read lists", Self::MOST_ROWS))
  }
}
