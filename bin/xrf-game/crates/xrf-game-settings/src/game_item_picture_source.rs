use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// Where an item's inventory picture comes from when its tree gives it only a place on the inventory sheet.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub enum GameItemPictureSource {
  /// The sheet, as X-Ray shows it.
  Sheet,
  /// Its model, drawn as the picture is first shown and kept between runs; the sheet's shows until then.
  #[default]
  Model,
}
