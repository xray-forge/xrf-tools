use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::line::arguments::game_capture_mode::GameCaptureMode;
use crate::line::arguments::game_input::GameInput;
use crate::line::arguments::game_pose_camera::GamePoseCamera;
use crate::line::arguments::read::game_read_subject::GameReadSubject;
use crate::line::arguments::wait::game_wait_request::GameWaitRequest;

/// Game request, named by the line's `kind`. [`Self::check`] holds every state-free bound and runs in both bridge and
/// game, so both refuse the same requests in the same words. Limits refuse rather than clamp, and numbers must be
/// finite, since an infinite `f32` serializes as JSON `null`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameRequestKind {
  /// Reads a developer panel as JSON, its subject's `what` and arguments beside the kind.
  Read {
    /// Subject and arguments.
    #[serde(flatten)]
    subject: GameReadSubject,
  },
  /// Places `camera` (the actor's by default) at `position` looking at `target`, in engine space.
  Pose {
    /// Camera position in metres.
    position: [f32; 3],
    /// Look target in metres.
    target: [f32; 3],
    /// Camera to place.
    #[serde(default)]
    camera: GamePoseCamera,
    /// Whether the view is covered across the jump, black until it settles.
    #[serde(default)]
    fade: bool,
  },
  /// Plays `inputs` in order after earlier ones; answered after the last step, including its wait.
  Input {
    /// Steps, in order.
    inputs: Vec<GameInput>,
  },
  /// Runs `line` in the game console, answered with the console's lines.
  Console {
    /// Console line, at most [`GameRequestKind::MOST_LINE_CHARS`] characters.
    line: String,
  },
  /// Waits for a goal, answered when met or failed: at timeout, or at once when the loop is stopped or stands still
  /// short of a tick or time goal.
  Wait(GameWaitRequest),
  /// Writes the view's next frame as a PNG in the game captures directory, in `mode` (presented frame by default).
  /// Answered once written, with path, size and metadata.
  Capture {
    /// Capture content.
    #[serde(default)]
    mode: GameCaptureMode,
  },
  /// Quits the game as its close button does.
  Quit,
}

impl GameRequestKind {
  /// Maximum pose coordinate per axis in metres.
  pub const MOST_COORDINATE: f32 = 100_000.0;

  /// Maximum console line length in characters, refused before it crosses the bridge.
  pub const MOST_LINE_CHARS: usize = 32_768;

  /// Returns why the request cannot be taken: an invalid read (`GameReadSubject::check`), pose coordinate, input step
  /// (`GameInput::check`) or total input past [`GameInput::LONGEST`], console line, or wait (`GameWaitRequest::check`).
  /// `None` when valid.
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

  /// Returns why console `line` exceeds [`Self::MOST_LINE_CHARS`], if it does; shared by `console` and wait requests.
  pub fn check_line(line: &str) -> Option<String> {
    let length: usize = line.chars().count();

    (length > Self::MOST_LINE_CHARS).then(|| {
      format!(
        "a console line of {length} characters is past the {} one may be",
        Self::MOST_LINE_CHARS
      )
    })
  }

  /// Returns why pose `coordinates` are invalid, if any is not finite or exceeds [`Self::MOST_COORDINATE`]. The console
  /// `camera pose` line uses the same check.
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

  /// Returns why `inputs` cannot be played, if a step is invalid or all exceed [`GameInput::LONGEST`].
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
