use serde::Serialize;

use crate::composition::{ShownPictureSource, SlotKeptReason};

/// What a slot of a composed sheet was given.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum SheetSlotContent {
  /// The picture of one of its items.
  Shown {
    section: String,
    source: ShownPictureSource,
    /// The others in the slot whose own pictures are of something else.
    unlike: Vec<String>,
    /// Whether a person picked it among those sharing the slot.
    is_picked: bool,
  },
  /// Nothing, so it keeps what it showed, if anything.
  Kept { reason: SlotKeptReason, is_blank: bool },
}

impl SheetSlotContent {
  /// The item a person picked for the slot to show, or none where its items chose.
  pub fn find_picked(&self) -> Option<&str> {
    match self {
      Self::Shown {
        section,
        is_picked: true,
        ..
      } => Some(section),
      Self::Shown { .. } | Self::Kept { .. } => None,
    }
  }
}
