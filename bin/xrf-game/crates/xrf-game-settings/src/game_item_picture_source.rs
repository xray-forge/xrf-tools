use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Source of an item's inventory picture when its tree gives it only a place on the inventory sheet.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum GameItemPictureSource {
  /// Inventory sheet, as in X-Ray.
  Sheet,
  /// Item's model, drawn when the picture is first shown and kept between runs; the sheet's picture shows until then.
  #[default]
  Model,
}
