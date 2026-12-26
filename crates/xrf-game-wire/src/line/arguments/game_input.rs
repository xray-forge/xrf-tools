use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::line::game_request_kind::GameRequestKind;

/// Input step played into the game as the window would deliver it, named by its `type`.
///
/// Keys are SDL scancode names (`W`, `Grave` for the console, `Return`, `Left Shift`), buttons are `left`, `right` or
/// `middle`, and positions are window coordinates. Steps without waits between them arrive in one frame, where a press
/// and release make no drag, so `mouse_down`, moves and `mouse_up` need waits; `drag` and `press` add their own. An
/// argument the step's type does not take is refused when the line is read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum GameInput {
  /// Taps a key long enough for the next tick to take it; later steps run after the release. A tap on a movement key
  /// moves the actor a few centimetres; to walk, use `down`, `wait`, `up`.
  Press {
    /// SDL key name, at most [`GameInput::MOST_KEY_CHARS`] characters.
    key: String,
  },
  /// Holds a key down until a matching `up`.
  Down {
    /// SDL key name, at most [`GameInput::MOST_KEY_CHARS`] characters.
    key: String,
  },
  /// Releases a key held by `down`.
  Up {
    /// SDL key name, at most [`GameInput::MOST_KEY_CHARS`] characters.
    key: String,
  },
  /// Types text while the window accepts text.
  Text {
    /// Typed text, at most [`GameInput::MOST_TEXT_CHARS`] characters.
    text: String,
  },
  /// Moves the mouse by `dx` and `dy` counts in one event, which turns a grabbed camera in one frame; use `turn` for
  /// smooth turns. `x` and `y` together position a free pointer; without them it stays in place.
  Move {
    /// Mouse counts, positive right.
    #[serde(default)]
    dx: f32,
    /// Mouse counts, positive down.
    #[serde(default)]
    dy: f32,
    /// Pointer position across the window, given with `y`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    x: Option<f32>,
    /// Pointer position down the window, given with `x`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    y: Option<f32>,
  },
  /// Turns the camera by `dx` and `dy` mouse counts over `ms` ([`Self::TURN`] by default), one motion per loop tick,
  /// for example to steer a walk. The pointer stays in place; later steps run after the turn.
  Turn {
    /// Mouse counts, positive right.
    #[serde(default)]
    dx: f32,
    /// Mouse counts, positive down.
    #[serde(default)]
    dy: f32,
    /// Turn duration in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ms: Option<u64>,
  },
  /// Clicks `button` at `x` and `y`, down and up in one frame.
  Click {
    /// Window x.
    x: f32,
    /// Window y.
    y: f32,
    /// Button, `left` by default.
    #[serde(default)]
    button: Option<String>,
  },
  /// Holds `button` down at `x` and `y` until a `mouse_up`.
  MouseDown {
    /// Window x.
    x: f32,
    /// Window y.
    y: f32,
    /// Button, `left` by default.
    #[serde(default)]
    button: Option<String>,
  },
  /// Releases `button` at `x` and `y`.
  MouseUp {
    /// Window x.
    x: f32,
    /// Window y.
    y: f32,
    /// Button, `left` by default.
    #[serde(default)]
    button: Option<String>,
  },
  /// Drags `button` from `x`, `y` to `to_x`, `to_y` over `ms` ([`Self::DRAG`] by default): a press, moves in frames of
  /// their own, and a release. Later steps run after the release.
  Drag {
    /// Start x.
    x: f32,
    /// Start y.
    y: f32,
    /// End x.
    to_x: f32,
    /// End y.
    to_y: f32,
    /// Button, `left` by default.
    #[serde(default)]
    button: Option<String>,
    /// Move duration in milliseconds.
    #[serde(default)]
    ms: Option<u64>,
  },
  /// Turns the mouse wheel by `dy` lines, positive up.
  Wheel {
    /// Lines, positive up.
    dy: f32,
  },
  /// Waits before later steps.
  Wait {
    /// Duration in milliseconds.
    ms: u64,
  },
}

impl GameInput {
  /// Maximum mouse counts of a `move` or `turn` in either direction, 250 radians at the default sensitivity.
  pub const MOST_COUNTS: f32 = 100_000.0;

  /// Maximum absolute value of a pointer coordinate, in pixels.
  pub const MOST_PLACE: f32 = 100_000.0;

  /// Maximum wheel lines of one step in either direction.
  pub const MOST_WHEEL_LINES: f32 = 1_000.0;

  /// Maximum length of `text` in characters, the same as for a console line.
  pub const MOST_TEXT_CHARS: usize = GameRequestKind::MOST_LINE_CHARS;

  /// Maximum key name length in characters.
  pub const MOST_KEY_CHARS: usize = 64;

  /// Time a press holds its key: four loop ticks at 100 Hz, so a tick falls between down and up despite late delivery
  /// (about 8 ms) or long ticks (up to about 25 ms).
  pub const PRESS: Duration = Duration::from_millis(40);

  /// Default turn duration.
  pub const TURN: Duration = Duration::from_millis(300);

  /// Default drag duration.
  pub const DRAG: Duration = Duration::from_millis(300);

  /// Minimum gap between a drag's events, above the overlay's fastest build interval of 8 ms, so egui sees each event
  /// in a build of its own. It is also the shortest move of a drag.
  pub const DRAG_STEP: Duration = Duration::from_millis(25);

  /// Maximum total duration of one request's steps, below the bridge's answer wait
  /// ([`GameRequest::ANSWER_WAIT`](crate::GameRequest::ANSWER_WAIT)).
  pub const LONGEST: Duration = Duration::from_secs(20);

  /// Returns the reason the step cannot be played: counts, positions or wheel lines out of bounds or not finite, a
  /// pointer position with one coordinate, or an overlong key name or text. `None` when valid. The game resolves key
  /// and button names.
  pub fn check(&self) -> Option<String> {
    match self {
      Self::Move { dx, dy, x, y } => Self::check_counts(*dx, *dy).or_else(|| match (x, y) {
        (Some(x), Some(y)) => Self::check_places(&[*x, *y]),
        (None, None) => None,
        _ => Some(String::from("a move places the pointer by both x and y, or by neither")),
      }),
      Self::Turn { dx, dy, .. } => Self::check_counts(*dx, *dy),
      Self::Click { x, y, .. } | Self::MouseDown { x, y, .. } | Self::MouseUp { x, y, .. } => {
        Self::check_places(&[*x, *y])
      }
      Self::Drag { x, y, to_x, to_y, .. } => Self::check_places(&[*x, *y, *to_x, *to_y]),
      Self::Wheel { dy } => (!(dy.is_finite() && dy.abs() <= Self::MOST_WHEEL_LINES)).then(|| {
        format!(
          "a wheel's {dy} lines are past the {} lines a wheel step may turn",
          Self::MOST_WHEEL_LINES
        )
      }),
      Self::Press { key } | Self::Down { key } | Self::Up { key } => Self::check_key(key),
      Self::Text { text } => Self::check_text(text),
      Self::Wait { .. } => None,
    }
  }

  /// Returns the time the step delays later steps: the hold of a press, the duration of a wait, turn or drag, plus
  /// [`Self::DRAG_STEP`] at each end of a drag. Other steps take none.
  pub fn get_length(&self) -> Duration {
    match self {
      Self::Press { .. } => Self::PRESS,
      Self::Wait { ms } => Duration::from_millis(*ms),
      Self::Turn { ms, .. } => ms.map_or(Self::TURN, Duration::from_millis),
      Self::Drag { ms, .. } => ms
        .map_or(Self::DRAG, Duration::from_millis)
        .max(Self::DRAG_STEP)
        .saturating_add(Self::DRAG_STEP * 2),
      Self::Down { .. }
      | Self::Up { .. }
      | Self::Text { .. }
      | Self::Move { .. }
      | Self::Click { .. }
      | Self::MouseDown { .. }
      | Self::MouseUp { .. }
      | Self::Wheel { .. } => Duration::ZERO,
    }
  }

  /// Returns the reason the counts `dx` and `dy` are invalid; `None` when valid.
  fn check_counts(dx: f32, dy: f32) -> Option<String> {
    [dx, dy]
      .into_iter()
      .find(|count| !(count.is_finite() && count.abs() <= Self::MOST_COUNTS))
      .map(|count| {
        format!(
          "a mouse count of {count} is past the {} counts a move or a turn may carry",
          Self::MOST_COUNTS
        )
      })
  }

  /// Returns the reason `key` is too long; `None` when it fits.
  fn check_key(key: &str) -> Option<String> {
    let length: usize = key.chars().count();

    (length > Self::MOST_KEY_CHARS).then(|| {
      format!(
        "a key name of {length} characters is past the {} a key's name may be",
        Self::MOST_KEY_CHARS
      )
    })
  }

  /// Returns the reason `text` is too long; `None` when it fits.
  fn check_text(text: &str) -> Option<String> {
    let length: usize = text.chars().count();

    (length > Self::MOST_TEXT_CHARS).then(|| {
      format!(
        "a typed text of {length} characters is past the {} a text step may type",
        Self::MOST_TEXT_CHARS
      )
    })
  }

  /// Returns the reason a coordinate of `places` is invalid: not finite or past [`Self::MOST_PLACE`]. `None` when
  /// valid.
  fn check_places(places: &[f32]) -> Option<String> {
    places
      .iter()
      .find(|place| !(place.is_finite() && place.abs() <= Self::MOST_PLACE))
      .map(|place| {
        format!(
          "a place of {place} in the window is past the {} pixels a place may lie from its corner",
          Self::MOST_PLACE
        )
      })
  }
}
