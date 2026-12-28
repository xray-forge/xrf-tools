/// Width of a description's three times, the size of `time_t` in the tool that wrote the visual.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OgfDescriptionTimeWidth {
  /// Four bytes per time.
  Narrow,
  /// Eight bytes per time.
  Wide,
}

impl OgfDescriptionTimeWidth {
  /// Returns the bytes of one time.
  pub const fn get_size(self) -> u64 {
    match self {
      Self::Narrow => 4,
      Self::Wide => 8,
    }
  }
}
