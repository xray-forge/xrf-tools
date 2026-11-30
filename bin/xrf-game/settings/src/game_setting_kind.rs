/// What kind of value a setting takes, as the settings hold it at its path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameSettingKind {
  /// `true` or `false`, LTX's `on`, `yes`, `1` and their opposites too.
  Flag,
  /// A whole number.
  WholeNumber,
  /// A number with a fraction.
  Number,
  /// One word of a fixed list, its variants.
  Variant,
  /// Any text.
  Text,
  /// A list of values, comma-separated, replaced whole.
  List,
  /// An optional setting left unset, whose kind the settings cannot tell while it holds nothing.
  Unset,
}

impl GameSettingKind {
  /// How `help` says it.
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
