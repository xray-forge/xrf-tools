use serde_json::Value;
use xrf_game_command::CommandAnswering;

/// Console answer to a line: the lines to show, whether it failed, and an optional typed value.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConsoleAnswer {
  pub lines: Vec<String>,
  pub is_failed: bool,
  /// Typed answer of a `CommandAnswering` command, which the bridge gives an agent as structured content and the
  /// console never shows.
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

  /// Creates a successful answer of command `C` with `lines` and its typed `answer`.
  ///
  /// An answer serde cannot write, which a derived one never is, is dropped and the lines alone remain.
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
