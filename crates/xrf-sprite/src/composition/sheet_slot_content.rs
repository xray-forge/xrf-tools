use serde::Serialize;

use crate::composition::{ShownPictureSource, SlotKeptReason};

/// Content given to a slot of a composed sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum SheetSlotContent {
  /// Picture of one of its items.
  Shown {
    section: String,
    source: ShownPictureSource,
    /// Other sections in the slot whose own pictures show something else.
    unlike: Vec<String>,
    /// Whether a person picked the item.
    is_picked: bool,
  },
  /// Current picture of the slot, kept; `is_blank` when it showed nothing.
  Kept { reason: SlotKeptReason, is_blank: bool },
}

impl SheetSlotContent {
  /// Returns the section a person picked for the slot, or `None` where the choice was automatic.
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
