use serde::Serialize;
use xrf_item::ItemIconSource;

/// Where the picture of an item on a composed sheet came from.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ShownPictureSource {
  /// The texture the item names for itself.
  File,
  /// The texture rendered from its model that the tree already held.
  Rendered,
  /// Its model, drawn for this sheet.
  Model,
}

impl From<&ItemIconSource> for ShownPictureSource {
  /// Where a new sheet takes the picture of an item shown from `source`: its model stands in for its place on the old
  /// one.
  fn from(source: &ItemIconSource) -> Self {
    match source {
      ItemIconSource::File { .. } => Self::File,
      ItemIconSource::Rendered { .. } => Self::Rendered,
      ItemIconSource::Sheet { .. } | ItemIconSource::Model => Self::Model,
    }
  }
}
