/// Kind of value a setting holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameSettingKind {
  /// `true` or `false`, also LTX's `on`, `yes`, `1` and opposites.
  Flag,
  /// Whole number.
  WholeNumber,
  /// Fractional number.
  Number,
  /// One word from a fixed list.
  Variant,
  /// Any text.
  Text,
  /// Comma-separated list, replaced whole.
  List,
  /// Unset optional setting, whose kind cannot be told while empty.
  Unset,
}

impl GameSettingKind {
  /// Returns the kind name `help` shows.
  pub fn describe(self) -> &'static str {
    match self {
      Self::Flag => "a flag: true or false (on, off, yes, no, 1 and 0 too)",
      Self::WholeNumber => "a whole number",
      Self::Number => "a number",
      Self::Variant => "one word of a list",
      Self::Text => "a text",
      Self::List => "a list, its values separated by commas, replaced whole",
      Self::Unset => "unset: an optional setting holding nothing; none unsets it again",
    }
  }
}
