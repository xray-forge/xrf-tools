/// Priority of a handle's loads: every load of a higher one runs before any of a lower one, whatever their
/// `LoadPriority`.
///
/// A shown level streams at `Highest`; one only kept loaded uses the priority its host sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StreamingPriority {
  Highest,
  High,
  Normal,
  Low,
  Lowest,
}

impl StreamingPriority {
  /// Returns the priority whose `as u8` value is `ordinal`, or `None` for any other value.
  pub(crate) fn from_ordinal(ordinal: u8) -> Option<Self> {
    match ordinal {
      0 => Some(Self::Highest),
      1 => Some(Self::High),
      2 => Some(Self::Normal),
      3 => Some(Self::Low),
      4 => Some(Self::Lowest),
      _ => None,
    }
  }
}
