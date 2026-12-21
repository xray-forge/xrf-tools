/// How soon the loads of a handle run against those of other handles (`LoadHandle::set_priority`): every load of a
/// higher priority before any of a lower one, each load's class (`LoadPriority`) ordering those of one priority. A
/// level a viewport shows streams at the highest; one only kept loaded at what its host sets, by how soon it may be
/// shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StreamingPriority {
  Highest,
  High,
  Normal,
  Low,
  Lowest,
}

impl StreamingPriority {
  /// The priority `self as u8` gave, none for any other value, as a handle keeps its own in an atomic.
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
