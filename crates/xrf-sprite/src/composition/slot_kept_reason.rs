use serde::Serialize;

/// Reason a slot of a composed sheet keeps what it showed.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SlotKeptReason {
  /// None of its items has a picture besides the sheet's.
  Unpictured,
  /// No picture is shared by more than half of its items.
  Disputed,
  /// The picture of `section`, the chosen item, could not be read or drawn.
  Failed { section: String, error: String },
}
