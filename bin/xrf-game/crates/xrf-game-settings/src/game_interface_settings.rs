use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::game_item_picture_settings::GameItemPictureSettings;

/// Settings of the player's screens.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameInterfaceSettings {
  pub item_pictures: GameItemPictureSettings,
}
