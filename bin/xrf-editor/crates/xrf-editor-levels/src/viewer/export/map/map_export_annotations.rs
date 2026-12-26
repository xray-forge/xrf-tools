use serde::Deserialize;

/// Use of the annotations SVG beside a capture in the map's export.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum MapExportAnnotations {
  /// Drawn over the map.
  Over,
  /// Without the map, on a transparent background.
  Alone,
}
