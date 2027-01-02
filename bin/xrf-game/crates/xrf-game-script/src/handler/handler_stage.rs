/// When a handler is called.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HandlerStage {
  /// Before the event, which it may change or refuse.
  Before,
  /// After the event, which it only hears of.
  After,
}

impl HandlerStage {
  /// Returns the stage name: `before` or `after`.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Before => "before",
      Self::After => "after",
    }
  }
}
