use serde::Serialize;
use xrf_item::ItemIconSource;

/// Source of an item's picture on a composed sheet.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ShownPictureSource {
  /// Texture the item names for itself.
  File,
  /// Texture the tree already held, rendered from the item's model.
  Rendered,
  /// Item's model, drawn for this sheet.
  Model,
}

impl From<&ItemIconSource> for ShownPictureSource {
  /// Returns where a new sheet takes the picture from; an item shown from the old sheet is drawn from its model.
  fn from(source: &ItemIconSource) -> Self {
    match source {
      ItemIconSource::File { .. } => Self::File,
      ItemIconSource::Rendered { .. } => Self::Rendered,
      ItemIconSource::Sheet { .. } | ItemIconSource::Model => Self::Model,
    }
  }
}
