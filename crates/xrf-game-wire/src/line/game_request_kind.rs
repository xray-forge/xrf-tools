use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::exposed::game_exposed_commands::GameExposedCommands;
use crate::line::arguments::game_capture_mode::GameCaptureMode;
use crate::line::arguments::game_input::GameInput;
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
  /// Runs `name`, a command the bridge offers as a tool of its own (`GameExposedCommands`), with `values`, answered
  /// with the console's lines once the command answers, as a console line is, and its typed answer where it declares
  /// one (`GameConsoleResult`).
  Command {
    /// The command's whole name, as a line starts with it (`camera pose`).
    name: String,
    /// Its arguments by name, a JSON object its signature checks.
    values: Value,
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
  /// Maximum console line length in characters, refused before it crosses the bridge.
  pub const MOST_LINE_CHARS: usize = 32_768;

  /// Returns why the request cannot be taken: an invalid read (`GameReadSubject::check`), command or its values
  /// (`check_command`), input step (`GameInput::check`) or total input past [`GameInput::LONGEST`], console line, or
  /// wait (`GameWaitRequest::check`). `None` when valid.
  pub fn check(&self) -> Option<String> {
    match self {
      Self::Read { subject } => subject.check(),
      Self::Command { name, values } => Self::check_command(name, values),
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

  /// Returns why command `name` cannot run with `values`: it is no exposed command, or its signature refuses them, in
  /// the words a console line's refusal takes.
  fn check_command(name: &str, values: &Value) -> Option<String> {
    GameExposedCommands::require(name)
      .and_then(|command| command.read_values(values).map_err(|refusal| refusal.to_string()))
      .err()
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
