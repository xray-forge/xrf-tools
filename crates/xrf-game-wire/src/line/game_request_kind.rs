use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::line::arguments::game_capture_mode::GameCaptureMode;
use crate::line::arguments::game_input::GameInput;
use crate::line::arguments::wait::game_wait_request::GameWaitRequest;

/// Game request, named by the line's `kind`. [`Self::check`] holds every state-free bound and runs in both bridge and
/// game, so both refuse the same requests in the same words. Limits refuse rather than clamp, and numbers must be
/// finite, since an infinite `f32` serializes as JSON `null`. A read's or a command's name and values are the game's to
/// judge, by what it describes: the check holds only their shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameRequestKind {
  /// Reads what `name`, a read the game describes (`GameDescription::reads`), answers as JSON, with `values`. The game
  /// refuses a name it describes no read by and values the read's signature refuses, in the console's words.
  Read {
    /// The read's name (`alife`).
    name: String,
    /// Its arguments by name, a JSON object the game reads against the read's signature.
    values: Value,
  },
  /// Runs `name`, a command the game describes as exposed to agents as a call of its own (an `exposure` in its
  /// `GameDescription`), with `values`, answered with the console's lines once the command answers, as a console line
  /// is, and its typed answer where it declares one (`GameConsoleResult`). The game refuses a name it offers no tool by
  /// and values its signature refuses, in the console's words.
  Command {
    /// The command's whole name, as a line starts with it (`camera pose`).
    name: String,
    /// Its arguments by name, a JSON object the game reads against the command's signature.
    values: Value,
  },
  /// Answers the game's description of the interfaces it holds (`GameDescription`), the one `xrf-game help --json`
  /// prints, whose digest its `ready` event and attach file carry, with the run's level beside it
  /// (`GameDescribeResult`).
  Describe,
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

  /// Returns why the request cannot be taken: a read's or a command's shape (`check_call`), input step
  /// (`GameInput::check`) or total input past [`GameInput::LONGEST`], console line, or wait (`GameWaitRequest::check`).
  /// `None` when valid.
  pub fn check(&self) -> Option<String> {
    match self {
      Self::Read { name, values } => Self::check_call("read", name, values),
      Self::Command { name, values } => Self::check_call("command", name, values),
      Self::Input { inputs } => Self::check_inputs(inputs),
      Self::Console { line } => Self::check_line(line),
      Self::Wait(request) => request.check(),
      Self::Describe | Self::Capture { .. } | Self::Quit => None,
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

  /// Returns why the shape of a `kind` request, calling `name` with `values`, cannot be taken: a blank name, a name or
  /// values written past [`Self::MOST_LINE_CHARS`], as a console line is held, or values that are no object. Whether
  /// the game offers the name and takes its values is the game's to say.
  fn check_call(kind: &str, name: &str, values: &Value) -> Option<String> {
    if name.trim().is_empty() {
      return Some(format!("a {kind} request names the {kind} it runs"));
    }

    if let Some(reason) = Self::check_line(name) {
      return Some(reason);
    }

    if !values.is_object() {
      return Some(format!("{name}'s arguments must be an object"));
    }

    let length: usize = values.to_string().chars().count();

    (length > Self::MOST_LINE_CHARS).then(|| {
      format!(
        "{name}'s arguments written are {length} characters, past the {} a console line may be",
        Self::MOST_LINE_CHARS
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
