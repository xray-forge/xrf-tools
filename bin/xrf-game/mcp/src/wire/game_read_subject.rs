use serde::{Deserialize, Serialize};

use crate::wire::game_frame_section::GameFrameSection;

/// What a read asks the game to answer as JSON, named by `what`: what one developer panel shows, read through the
/// panel's own read. Counts left out take the panel's own; one past its bound is refused (`check`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum GameReadSubject {
  /// Where the game stands: its level, tick, time of day and factor, the camera, A-Life's counts, whether a replay
  /// plays, and what presentation shows.
  Status,
  /// Where A-Life stands, its last update, and up to `rows` online objects and squads nearest the player.
  Alife {
    /// Rows of objects and of squads, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// What A-Life told, as presentation keeps its last events: up to `rows` of those told after the tick `after_tick`
  /// (every one kept unless given), the newest first, with how many more matched and how many the history let go since
  /// the game began.
  Events {
    /// Only events told at a later tick, at most [`Self::MOST_TICK`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    after_tick: Option<u64>,
    /// Events listed, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// One object of the registry by the id `inspect` takes; named apart from the request's own `id`, which shares its
  /// line.
  Object {
    /// The object's id, at most [`Self::MOST_OBJECT_ID`].
    object_id: u64,
  },
  /// Up to `rows` objects whose name, section, class or story id holds `text`, ignoring case, or whose id it is, on any
  /// level, online or not: those on the actor's level nearest it first, then the rest in id order, with how many more
  /// matched.
  Find {
    /// What is looked for: at least one character that is not white space, at most [`Self::MOST_TEXT_CHARS`].
    text: String,
    /// Rows found, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<u64>,
  },
  /// The latest frame report's `sections`, the frame times summed over the last `seconds`.
  Frame {
    /// The sections answered, `GameFrameSection::DEFAULT` unless given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sections: Option<Vec<GameFrameSection>>,
    /// How far back the frame times are summed, above 0 and at most [`Self::MOST_SECONDS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seconds: Option<f32>,
  },
  /// The weather presentation plays and the view's report of it, with the time of day.
  Weather,
  /// What the level shown plays and how it is heard, up to `voices` voices, the loudest first.
  Sound {
    /// Voices listed, at most [`Self::MOST_ROWS`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    voices: Option<u64>,
  },
}

impl GameReadSubject {
  /// The most rows of objects and squads, or voices, a read may ask for: four times the panels' own.
  pub const MOST_ROWS: u64 = 200;

  /// The longest span the frame times may be summed over, in seconds: what the game keeps of them.
  pub const MOST_SECONDS: f32 = 10.0;

  /// The largest object id: the 53 bits an id holds, the largest whole number a JSON client writes exactly.
  pub const MOST_OBJECT_ID: u64 = (1 << 53) - 1;

  /// The largest tick an events read is asked after: as an id, the largest whole number a JSON client writes exactly.
  pub const MOST_TICK: u64 = (1 << 53) - 1;

  /// The longest text a find looks for, in characters: longer than any name, section or class a level holds.
  pub const MOST_TEXT_CHARS: usize = 200;

  /// Why the read cannot be taken, none where it can: a count past [`Self::MOST_ROWS`], a span that is no finite number
  /// above 0 and at most [`Self::MOST_SECONDS`], an id past [`Self::MOST_OBJECT_ID`], a tick past [`Self::MOST_TICK`],
  /// or a find's text that is blank or longer than [`Self::MOST_TEXT_CHARS`].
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

  /// Why a find cannot look for `text`, none where it holds a character that is not white space and is at most
  /// [`Self::MOST_TEXT_CHARS`] long.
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

  /// Why `count`, the argument `name`, cannot be read, none within [`Self::MOST_ROWS`].
  fn check_rows(name: &str, count: u64) -> Option<String> {
    (count > Self::MOST_ROWS).then(|| format!("'{name}' {count} is past the {} a read lists", Self::MOST_ROWS))
  }
}
