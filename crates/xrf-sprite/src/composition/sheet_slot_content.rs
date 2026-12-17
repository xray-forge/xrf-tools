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
  },
  /// Nothing, so it keeps what it showed, if anything.
  Kept { reason: SlotKeptReason, is_blank: bool },
}
