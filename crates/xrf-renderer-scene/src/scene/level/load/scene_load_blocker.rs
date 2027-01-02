use std::fmt;

use xrf_renderer_contract::RenderContentKind;

/// Something that keeps a level from being ready, with its count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SceneLoadBlocker {
  /// Kind of content still to come or still being built.
  Content(RenderContentKind),
  /// Posted updates the scene has not applied.
  Updates(u32),
  /// Posted sectors the scene has not added.
  Sectors(u32),
  /// Skeletons still being read; their objects stand in the bind pose meanwhile.
  Skeletons(u32),
  /// Acceleration structures not built yet, so rays miss their geometry.
  Structures(u32),
  /// Textures not settled yet, drawn as placeholders meanwhile.
  Textures(u32),
}

impl SceneLoadBlocker {
  /// Returns how many items block the level; one for a kind of content.
  pub(crate) fn count(&self) -> u32 {
    match self {
      Self::Content(_) => 1,
      Self::Updates(count)
      | Self::Sectors(count)
      | Self::Skeletons(count)
      | Self::Structures(count)
      | Self::Textures(count) => *count,
    }
  }

  /// Returns whether `other` is the same kind of blocker, whatever its count.
  pub(crate) fn is_like(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Content(kind), Self::Content(other)) => kind == other,
      _ => std::mem::discriminant(self) == std::mem::discriminant(other),
    }
  }
}

impl fmt::Display for SceneLoadBlocker {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Content(kind) => formatter.write_str(kind.get_name()),
      Self::Updates(count) => write!(formatter, "{count} updates to apply"),
      Self::Sectors(count) => write!(formatter, "{count} sectors to take in"),
      Self::Skeletons(count) => write!(formatter, "{count} skeletons being read"),
      Self::Structures(count) => write!(formatter, "{count} acceleration structures to build"),
      Self::Textures(count) => write!(formatter, "{count} textures to settle"),
    }
  }
}
