use serde_json::Value;
use xrf_game_command::CommandAnswering;

/// Console answer to a line: lines to show, whether it failed, which the bridge reports as an error, and for a command
/// that answers a typed value (`CommandAnswering`) that value, which the console shows nothing of and the bridge
/// gives an agent as its tool's structured content.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleAnswer {
  pub lines: Vec<String>,
  pub is_failed: bool,
  /// The command's typed answer, as its declared answer writes it; none for an answer of lines alone.
  pub value: Option<Value>,
}

impl ConsoleAnswer {
  /// Creates a successful answer with `lines`.
  pub fn succeed(lines: Vec<String>) -> Self {
    Self {
      lines,
      is_failed: false,
      value: None,
    }
  }

  /// Creates a successful answer of command `C` with `lines` and `answer`, the typed answer it declares. An answer
  /// serde cannot write, which a derived one never is, answers its lines alone.
  pub fn answer<C: CommandAnswering>(lines: Vec<String>, answer: &C::Answer) -> Self {
    Self {
      lines,
      is_failed: false,
      value: serde_json::to_value(answer).ok(),
    }
  }

  /// Creates a failed answer with `reason`.
  pub fn fail(reason: impl Into<String>) -> Self {
    Self {
      lines: vec![reason.into()],
      is_failed: true,
      value: None,
    }
  }
}
