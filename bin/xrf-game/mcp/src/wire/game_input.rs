use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::wire::game_request_kind::GameRequestKind;

/// One step of input an agent plays into the game, as the window would deliver it, named by its `type`. Keys are named
/// as SDL names scancodes: `W`, `Grave` (the console key), `Return`, `Escape`, `Space`, `Left Shift`, `Up`. Mouse
/// buttons are `left`, `right` or `middle`, `left` unless given; places are in the window's coordinates.
///
/// Steps with no wait between them fall due at one instant and arrive in one frame, where an interface sees a press
/// and a release as no drag: a `mouse_down`, the moves after it and its `mouse_up` need waits between them, which
/// `drag` puts in itself. A `press` holds its key a few of the loop's ticks itself, so the game takes it down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GameInput {
  /// Taps a key: holds it down long enough for the game's next tick to take it, then lets it go; the steps after it
  /// come once it is let go. A tap of a movement key moves the actor a few centimetres; a walk is `down`, `wait`, `up`.
  Press {
    /// SDL's name of the key, at most [`GameInput::MOST_KEY_CHARS`] characters.
    key: String,
  },
  /// Holds a key down until an `up` for it.
  Down {
    /// SDL's name of the key, at most [`GameInput::MOST_KEY_CHARS`] characters.
    key: String,
  },
  /// Lets a key held by `down` go.
  Up {
    /// SDL's name of the key, at most [`GameInput::MOST_KEY_CHARS`] characters.
    key: String,
  },
  /// Types text, as the window gives it while it accepts text.
  Text {
    /// What is typed, at most [`GameInput::MOST_TEXT_CHARS`] characters.
    text: String,
  },
  /// Moves the mouse by `dx` and `dy` counts in one event, turning the camera by all of it in one frame while the
  /// cursor is grabbed: one jump of the look, which bends a walk; `turn` turns as a hand does. `x` and `y`, given
  /// together, place the pointer where it is free, and absent leave it where it was.
  Move {
    /// Mouse counts, right for more.
    #[serde(default)]
    dx: f32,
    /// Mouse counts, down for more.
    #[serde(default)]
    dy: f32,
    /// Where the pointer is placed across the window, with `y`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    x: Option<f32>,
    /// Where the pointer is placed down the window, with `x`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    y: Option<f32>,
  },
  /// Turns the camera by `dx` and `dy` mouse counts, as `move` counts them, over `ms` ([`Self::TURN`] unless given):
  /// motions a tick of the loop apart, each in a frame of its own, summing to the turn asked, as a hand turns a mouse.
  /// The pointer stays where it is; the steps after it come once it ends. What steers a walk.
  Turn {
    /// Mouse counts, right for more.
    #[serde(default)]
    dx: f32,
    /// Mouse counts, down for more.
    #[serde(default)]
    dy: f32,
    /// How long the turn takes, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ms: Option<u64>,
  },
  /// Clicks `button` at `x` and `y`: down and up in one frame.
  Click {
    /// Where across the window.
    x: f32,
    /// Where down the window.
    y: f32,
    /// The button, `left` unless given.
    #[serde(default)]
    button: Option<String>,
  },
  /// Holds `button` down at `x` and `y` until a `mouse_up`.
  MouseDown {
    /// Where across the window.
    x: f32,
    /// Where down the window.
    y: f32,
    /// The button, `left` unless given.
    #[serde(default)]
    button: Option<String>,
  },
  /// Lets `button` go at `x` and `y`.
  MouseUp {
    /// Where across the window.
    x: f32,
    /// Where down the window.
    y: f32,
    /// The button, `left` unless given.
    #[serde(default)]
    button: Option<String>,
  },
  /// Drags with `button` from `x`, `y` to `to_x`, `to_y` over `ms` ([`Self::DRAG`] unless given): the pointer placed at
  /// the start, the button held, moved there in steps that each arrive in a frame of their own, and let go, as a hand
  /// drags a window by its title or a value field. The steps after it come once it let go.
  Drag {
    /// Where the drag starts across the window.
    x: f32,
    /// Where the drag starts down the window.
    y: f32,
    /// Where it ends across the window.
    to_x: f32,
    /// Where it ends down the window.
    to_y: f32,
    /// The button, `left` unless given.
    #[serde(default)]
    button: Option<String>,
    /// How long the moves take, in milliseconds.
    #[serde(default)]
    ms: Option<u64>,
  },
  /// Turns the mouse wheel by `dy` lines, up for more.
  Wheel {
    /// Lines, up for more.
    dy: f32,
  },
  /// Waits before the steps after it.
  Wait {
    /// How long, in milliseconds.
    ms: u64,
  },
}

impl GameInput {
  /// The most mouse counts a `move` or a `turn` may carry either way: 250 radians at the game's starting sensitivity,
  /// so any turn a person makes fits, while a count no hand moves is refused before it turns the look.
  pub const MOST_COUNTS: f32 = 100_000.0;

  /// The furthest a place may lie from the window's corner either way, in pixels: past any display.
  pub const MOST_PLACE: f32 = 100_000.0;

  /// The most lines a `wheel` step may turn either way: far past any hand's flick.
  pub const MOST_WHEEL_LINES: f32 = 1_000.0;

  /// The longest text a `text` step may type, in characters: as long as a console line may be, since what is typed is
  /// most often one, and far past anything typed into a field.
  pub const MOST_TEXT_CHARS: usize = GameRequestKind::MOST_LINE_CHARS;

  /// The longest key name a `press`, `down` or `up` may give, in characters: past any name SDL gives a scancode.
  pub const MOST_KEY_CHARS: usize = 64;

  /// How long a press holds its key: four of the loop's ticks at its rate of 100 a second, so a tick falls between its
  /// down and its up however each is delivered. Either may reach the loop up to a main-thread frame late (about 8 ms at
  /// 130 frames a second), and a tick that runs long (a recording's digest, up to about 25 ms) takes every command come
  /// meanwhile at once; four ticks outlast both, and a press of a movement key still moves the actor a few centimetres.
  pub const PRESS: Duration = Duration::from_millis(40);

  /// How long a turn takes unless told.
  pub const TURN: Duration = Duration::from_millis(300);

  /// How long a drag's moves take unless told.
  pub const DRAG: Duration = Duration::from_millis(300);

  /// How far apart a drag's events fall at the least: past the developer layer's quickest build after input (8 ms) with
  /// room to spare, so each lands in a build of its own, where egui takes a press, its moves and its release in one
  /// build as no drag at all.
  pub const DRAG_STEP: Duration = Duration::from_millis(25);

  /// The longest one request's steps may run, their waits, presses, turns and drags summed: under the bridge's wait
  /// for its answer (`GameRequest::ANSWER_WAIT`).
  pub const LONGEST: Duration = Duration::from_secs(20);

  /// Why the step cannot be played, none where it can: a mouse count past [`Self::MOST_COUNTS`], a place past
  /// [`Self::MOST_PLACE`] or a wheel's lines past [`Self::MOST_WHEEL_LINES`], any of them no finite number, a move
  /// placing the pointer by one coordinate alone, a key's name longer than [`Self::MOST_KEY_CHARS`] or a typed text
  /// longer than [`Self::MOST_TEXT_CHARS`]. Which key or button a name means is the game's to read.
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

  /// How long the step holds the steps after it: a press its hold, a wait, a turn and a drag their time, a drag its
  /// step before the press and after the last move too; the rest none.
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

  /// Why mouse counts `dx` and `dy` cannot be played, none where they can.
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

  /// Why a key named `key` cannot be played, none where the name is at most [`Self::MOST_KEY_CHARS`] long.
  fn check_key(key: &str) -> Option<String> {
    let length: usize = key.chars().count();

    (length > Self::MOST_KEY_CHARS).then(|| {
      format!(
        "a key name of {length} characters is past the {} a key's name may be",
        Self::MOST_KEY_CHARS
      )
    })
  }

  /// Why `text` cannot be typed, none where it is at most [`Self::MOST_TEXT_CHARS`] long.
  fn check_text(text: &str) -> Option<String> {
    let length: usize = text.chars().count();

    (length > Self::MOST_TEXT_CHARS).then(|| {
      format!(
        "a typed text of {length} characters is past the {} a text step may type",
        Self::MOST_TEXT_CHARS
      )
    })
  }

  /// Why window coordinates `places` cannot be played, none where every one is a finite number within
  /// [`Self::MOST_PLACE`].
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
