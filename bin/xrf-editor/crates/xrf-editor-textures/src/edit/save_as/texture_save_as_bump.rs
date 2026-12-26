use serde::{Deserialize, Serialize};

/// Treatment of the original's bump map in a Save as.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TextureSaveAsBump {
  /// Copy the bump map files under the new name and point the copy's descriptor at them.
  #[default]
  Own,
  /// Copy no bump map files; the copy keeps using the original's.
  Shared,
}
