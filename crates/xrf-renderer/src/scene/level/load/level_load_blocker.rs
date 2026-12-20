use std::fmt;

use xrf_renderer_contract::LevelPart;

/// One thing that keeps a level from being ready, with what it waits for, said in the log while it opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LevelLoadBlocker {
  /// A part the load waits for not finished yet (`LevelPart::LOADED`).
  Part(LevelPart),
  /// Sectors the world posted that the scene has not taken in.
  Sectors(u32),
  /// Skeletons its objects asked for still being read, the objects in their bind pose meanwhile.
  Skeletons(u32),
  /// Acceleration structures of its static scene not built yet, so rays miss their geometry.
  Structures(u32),
  /// Textures it samples not settled yet, drawn in their placeholder meanwhile.
  Textures(u32),
}

impl LevelLoadBlocker {
  /// How many of its thing block the level; one for a part.
  pub(crate) fn count(&self) -> u32 {
    match self {
      Self::Part(_) => 1,
      Self::Sectors(count) | Self::Skeletons(count) | Self::Structures(count) | Self::Textures(count) => *count,
    }
  }

  /// Whether it blocks on the same thing as `other`, however many of it.
  pub(crate) fn is_like(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Part(part), Self::Part(other)) => part == other,
      _ => std::mem::discriminant(self) == std::mem::discriminant(other),
    }
  }
}

impl fmt::Display for LevelLoadBlocker {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Part(part) => formatter.write_str(part.get_name()),
      Self::Sectors(count) => write!(formatter, "{count} sectors to take in"),
      Self::Skeletons(count) => write!(formatter, "{count} skeletons being read"),
      Self::Structures(count) => write!(formatter, "{count} acceleration structures to build"),
      Self::Textures(count) => write!(formatter, "{count} textures to settle"),
    }
  }
}
