use serde::{Deserialize, Serialize};

/// One step of input an agent plays into the game, as the window would deliver it, named by its `type`. Keys are named
/// as SDL names scancodes: `W`, `Grave` (the console key), `Return`, `Escape`, `Space`, `Left Shift`, `Up`. Mouse
/// buttons are `left`, `right` or `middle`, `left` unless given; places are in the window's coordinates.
///
/// Steps with no wait between them fall due at one instant and arrive in one frame, where an interface sees a press
/// and a release as no drag: a `mouse_down`, the moves after it and its `mouse_up` need waits between them, which
/// `drag` puts in itself.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GameInput {
  /// Presses a key and lets it go at once.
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
  /// Moves the mouse by `dx` and `dy`, turning the camera while the cursor is grabbed; `x` and `y`, given together,
  /// place the pointer where it is free, and absent leave it where it was.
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
