use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::wire::game_capture_mode::GameCaptureMode;
use crate::wire::game_input::GameInput;
use crate::wire::game_pose_camera::GamePoseCamera;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_wait_request::GameWaitRequest;

/// What a request asks of the game, named by its line's `kind`.
///
/// Every bound a request is held to that needs nothing of the game's state is [`Self::check`]'s, which the bridge runs
/// before it sends a request and the game runs again as it takes one, so both refuse the same requests in the same
/// words. A limit always refuses, never holds a value to it, and every number must be finite: a value past `f32`'s
/// range reads as infinite, which would write as JSON's `null`, a line the game cannot read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameRequestKind {
  /// Reads what a developer panel shows, as JSON, its subject's `what` and arguments beside the kind.
  Read {
    /// What is read, with its arguments.
    #[serde(flatten)]
    subject: GameReadSubject,
  },
  /// Stands `camera`, the actor's unless given, at `position` looking at `target`, in the engine's space.
  Pose {
    /// Where the camera stands, in metres.
    position: [f32; 3],
    /// The point it looks at, in metres.
    target: [f32; 3],
    /// Which camera stands there.
    #[serde(default)]
    camera: GamePoseCamera,
  },
  /// Plays `inputs` into the game in order, after any played before; answered once the last has run out, its last
  /// wait included.
  Input {
    /// The steps, in order.
    inputs: Vec<GameInput>,
  },
  /// Runs `line` in the game's console, as typed into its drawer, answered with the console's lines.
  Console {
    /// The line, as typed, at most [`GameRequestKind::MOST_LINE_CHARS`] characters.
    line: String,
  },
  /// Waits for its goal, the request's `goal` and arguments, `timeout_ms` and `console` beside the kind, answered once
  /// met or failed: at its timeout, or at once where the loop stands still short of a tick or time goal, or stopped.
  Wait(GameWaitRequest),
  /// Writes the view's next frame to a PNG file in the game's captures folder, as `mode` asks it, the presented frame
  /// unless given; answered once the file is written, with its path, its size and the metadata it carries.
  Capture {
    /// What the picture holds.
    #[serde(default)]
    mode: GameCaptureMode,
  },
  /// Quits the game as its close button does.
  Quit,
}

impl GameRequestKind {
  /// The furthest from the level's origin a pose stands, metres along any axis: well past any level.
  pub const MOST_COORDINATE: f32 = 100_000.0;

  /// The longest console line a request may run, in characters: far past any line typed or pasted, while a line no
  /// one writes is refused before it crosses the bridge as one JSON line.
  pub const MOST_LINE_CHARS: usize = 32_768;

  /// Why the request cannot be taken, none where it can: a read's count, span or id past its bound
  /// (`GameReadSubject::check`), a pose's coordinate that is no finite number within [`Self::MOST_COORDINATE`], an
  /// input step out of bounds (`GameInput::check`) or steps running past [`GameInput::LONGEST`], a console line longer
  /// than [`Self::MOST_LINE_CHARS`], or a wait's goal, timeout or console line out of bounds
  /// (`GameWaitRequest::check`).
  pub fn check(&self) -> Option<String> {
    match self {
      Self::Read { subject } => subject.check(),
      Self::Pose { position, target, .. } => Self::check_pose(position.iter().chain(target)),
      Self::Input { inputs } => Self::check_inputs(inputs),
      Self::Console { line } => Self::check_line(line),
      Self::Wait(request) => request.check(),
      Self::Capture { .. } | Self::Quit => None,
    }
  }

  /// Why the console line `line` cannot be run, none where it is at most [`Self::MOST_LINE_CHARS`] long: the bound a
  /// `console` request and a wait's `console` share.
  pub fn check_line(line: &str) -> Option<String> {
    let length: usize = line.chars().count();

    (length > Self::MOST_LINE_CHARS).then(|| {
      format!(
        "a console line of {length} characters is past the {} one may be",
        Self::MOST_LINE_CHARS
      )
    })
  }

  /// Why a pose of `coordinates`, its position's and its target's where it has one, cannot be stood, none where every
  /// coordinate is a finite number within [`Self::MOST_COORDINATE`]: the bound the game's console holds its `pose`
  /// line to as well, so a line and a request are refused in the same words.
  pub fn check_pose<'a>(coordinates: impl IntoIterator<Item = &'a f32>) -> Option<String> {
    let is_bounded: bool = coordinates
      .into_iter()
      .all(|coordinate| coordinate.is_finite() && coordinate.abs() <= Self::MOST_COORDINATE);

    (!is_bounded).then(|| {
      format!(
        "a pose's position and target must be finite numbers of at most {} m either way",
        Self::MOST_COORDINATE
      )
    })
  }

  /// Why `inputs` cannot be played, none where each step can and all of them run out within [`GameInput::LONGEST`].
  fn check_inputs(inputs: &[GameInput]) -> Option<String> {
    if let Some(reason) = inputs.iter().find_map(GameInput::check) {
      return Some(reason);
    }

    let length: Duration = inputs.iter().fold(Duration::ZERO, |length, input| {
      length.saturating_add(input.get_length())
    });

    (length > GameInput::LONGEST).then(|| {
      format!(
        "the steps' waits, presses, turns and drags run past {} s",
        GameInput::LONGEST.as_secs()
      )
    })
  }
}
