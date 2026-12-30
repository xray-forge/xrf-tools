#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TupleSeparator {
  Comma,
  Pipe,
}

impl TupleSeparator {
  /// Reads the separator a tuple's kind names, or returns `None` for a kind that is not a tuple.
  pub fn from_tuple_kind(kind: &str) -> Option<Self> {
    match kind {
      "tuple" | "tuple@comma" => Some(Self::Comma),
      "tuple@pipe" => Some(Self::Pipe),
      _ => None,
    }
  }

  pub fn as_char(self) -> char {
    match self {
      Self::Comma => ',',
      Self::Pipe => '|',
    }
  }

  pub fn as_name(self) -> &'static str {
    match self {
      Self::Comma => "comma",
      Self::Pipe => "pipe",
    }
  }
}
