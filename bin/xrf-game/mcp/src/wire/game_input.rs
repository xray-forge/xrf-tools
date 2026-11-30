use serde::{Deserialize, Serialize};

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
    key: String,
  },
  /// Holds a key down until an `up` for it.
  Down {
    key: String,
  },
  Up {
    key: String,
  },
  /// Types text, as the window gives it while it accepts text.
  Text {
    text: String,
  },
  /// Moves the mouse by `dx` and `dy` counts in one event, turning the camera by all of it in one frame while the
  /// cursor is grabbed: one jump of the look, which bends a walk; `turn` turns as a hand does. `x` and `y`, given
  /// together, place the pointer where it is free, and absent leave it where it was.
  Move {
    #[serde(default)]
    dx: f32,
    #[serde(default)]
    dy: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    x: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    y: Option<f32>,
  },
  /// Turns the camera by `dx` and `dy` mouse counts, as `move` counts them, over `ms` (300 unless given): motions a
  /// tick of the loop apart, each in a frame of its own, summing to the turn asked, as a hand turns a mouse. The
  /// pointer stays where it is; the steps after it come once it ends. What steers a walk.
  Turn {
    #[serde(default)]
    dx: f32,
    #[serde(default)]
    dy: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ms: Option<u64>,
  },
  /// Clicks `button` at `x` and `y`: down and up in one frame.
  Click {
    x: f32,
    y: f32,
    #[serde(default)]
    button: Option<String>,
  },
  /// Holds `button` down at `x` and `y` until a `mouse_up`.
  MouseDown {
    x: f32,
    y: f32,
    #[serde(default)]
    button: Option<String>,
  },
  /// Lets `button` go at `x` and `y`.
  MouseUp {
    x: f32,
    y: f32,
    #[serde(default)]
    button: Option<String>,
  },
  /// Drags with `button` from `x`, `y` to `to_x`, `to_y` over `ms` (300 unless given): the pointer placed at the start,
  /// the button held, moved there in steps that each arrive in a frame of their own, and let go, as a hand drags a
  /// window by its title or a value field. The steps after it come once it let go.
  Drag {
    x: f32,
    y: f32,
    to_x: f32,
    to_y: f32,
    #[serde(default)]
    button: Option<String>,
    #[serde(default)]
    ms: Option<u64>,
  },
  /// Turns the mouse wheel by `dy` lines, up for more.
  Wheel {
    dy: f32,
  },
  /// Waits before the steps after it.
  Wait {
    ms: u64,
  },
}

impl GameInput {
  /// The most mouse counts a `move` or a `turn` may carry either way: 250 radians at the game's starting sensitivity,
  /// so any turn a person makes fits, while a count no hand moves is refused before it turns the look.
  pub const MOST_COUNTS: f32 = 100_000.0;

  /// Why the step cannot be played, none where it can: a mouse count past [`Self::MOST_COUNTS`] or no finite number,
  /// a place or a wheel's lines that are no finite number. A count past `f32`'s range reads as infinite, which would
  /// write as JSON's `null`, a line the game cannot read.
  pub fn check(&self) -> Option<String> {
    match self {
      Self::Move { dx, dy, x, y } => {
        Self::check_counts(*dx, *dy).or_else(|| Self::check_places(&[x.unwrap_or_default(), y.unwrap_or_default()]))
      }
      Self::Turn { dx, dy, .. } => Self::check_counts(*dx, *dy),
      Self::Click { x, y, .. } | Self::MouseDown { x, y, .. } | Self::MouseUp { x, y, .. } => {
        Self::check_places(&[*x, *y])
      }
      Self::Drag { x, y, to_x, to_y, .. } => Self::check_places(&[*x, *y, *to_x, *to_y]),
      Self::Wheel { dy } => (!dy.is_finite()).then(|| String::from("a wheel's lines must be a finite number")),
      Self::Press { .. } | Self::Down { .. } | Self::Up { .. } | Self::Text { .. } | Self::Wait { .. } => None,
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

  /// Why window coordinates `places` cannot be played, none where every one is a finite number.
  fn check_places(places: &[f32]) -> Option<String> {
    places
      .iter()
      .any(|place| !place.is_finite())
      .then(|| String::from("a place in the window must be finite numbers"))
  }
}
