use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::line::arguments::game_capture_mode::GameCaptureMode;
use crate::line::arguments::game_input::GameInput;
use crate::line::arguments::wait::game_wait_request::GameWaitRequest;

/// Request to the game, named by the line's `kind`.
///
/// [`Self::check`] holds every bound that needs no game state. The bridge and the game both run it, so they refuse the
/// same requests in the same words. A value past a limit is refused, not clamped, and numbers must be finite, since an
/// infinite `f32` serializes as JSON `null`. For a read or a command only the shape is checked here; the game checks
/// the name and the values against its description.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameRequestKind {
  /// Runs the read `name` of the game's description ([`GameDescription::reads`](crate::GameDescription::reads)) with
  /// `values` and answers its JSON. The game refuses an unknown name and invalid values in the console's words.
  Read {
    /// Name of the read (`alife`).
    name: String,
    /// JSON object of the arguments by name, which the game checks against the read's signature.
    values: Value,
  },
  /// Runs the command `name`, which the game's description exposes to agents (`exposure`), with `values`. Once the
  /// command finishes, the answer has the console's lines and the typed answer if it declares one
  /// ([`GameConsoleResult`](crate::GameConsoleResult)). The game refuses a name it does not expose and invalid values
  /// in the console's words.
  Command {
    /// Full name of the command, as a line starts with it (`camera pose`).
    name: String,
    /// JSON object of the arguments by name, which the game checks against the command's signature.
    values: Value,
  },
  /// Answers the game's description, the one `xrf-game help --json` prints, with the run's level beside it
  /// ([`GameDescribeResult`](crate::GameDescribeResult)).
  Describe,
  /// Plays `inputs` in order after any earlier ones; answered once the last step has ended.
  Input {
    /// Steps in the order played.
    inputs: Vec<GameInput>,
  },
  /// Runs `line` in the game console and answers the console's lines.
  Console {
    /// Console line, at most [`GameRequestKind::MOST_LINE_CHARS`] characters.
    line: String,
  },
  /// Waits for a goal and is answered when it is met or fails. It fails at its timeout, or at once when the loop has
  /// stopped, or is paused short of a tick or time goal.
  Wait(GameWaitRequest),
  /// Writes the view's next frame in `mode` as a PNG in the game's captures directory. Answered once written, with the
  /// path, size and metadata.
  Capture {
    /// Content of the capture, the presented frame by default.
    #[serde(default)]
    mode: GameCaptureMode,
  },
  /// Quits the game as its close button does.
  Quit,
}

impl GameRequestKind {
  /// Maximum length of a console line in characters. It also bounds a call's name and its values written as JSON.
  pub const MOST_LINE_CHARS: usize = 32_768;

  /// Returns the reason the request cannot be taken: a read or command of a wrong shape, an invalid input step
  /// ([`GameInput::check`]) or total input above [`GameInput::LONGEST`], an overlong console line, or an invalid wait
  /// ([`GameWaitRequest::check`]). `None` when valid.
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

  /// Returns the reason console `line` is longer than [`Self::MOST_LINE_CHARS`]; `None` when it fits.
  pub fn check_line(line: &str) -> Option<String> {
    let length: usize = line.chars().count();

    (length > Self::MOST_LINE_CHARS).then(|| {
      format!(
        "a console line of {length} characters is past the {} one may be",
        Self::MOST_LINE_CHARS
      )
    })
  }

  /// Returns the reason the shape of a `kind` request for `name` with `values` cannot be taken: a blank name, a name or
  /// written values longer than [`Self::MOST_LINE_CHARS`], or values that are not an object. `None` when valid. The
  /// game checks whether it has the name and takes the values.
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

  /// Returns the reason `inputs` cannot be played: an invalid step, or a total above [`GameInput::LONGEST`]. `None`
  /// when valid.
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
