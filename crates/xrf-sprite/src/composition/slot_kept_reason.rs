use serde::Serialize;

/// Why a slot of a composed sheet keeps what it showed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SlotKeptReason {
  /// None of its items has a picture besides the sheet's.
  Unpictured,
  /// Its items' pictures are of different things, and no one of them is of most.
  Disputed,
  /// The picture of `section`, the item chosen, could not be had.
  Failed { section: String, error: String },
}
