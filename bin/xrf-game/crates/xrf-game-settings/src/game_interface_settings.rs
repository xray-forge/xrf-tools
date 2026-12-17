use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

use crate::game_item_picture_source::GameItemPictureSource;

/// How the player's screens show items.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameInterfaceSettings {
  pub item_pictures: GameItemPictureSource,
  /// Most pixels a picture has on each side of an inventory cell, whose size on screen it never changes: X-Ray's sheet
  /// has 50.
  #[setting(min = 8, max = 400, none = "as many as the screen shows")]
  pub item_picture_density: Option<u32>,
}

impl GameInterfaceSettings {
  /// The pixels a picture has across a cell drawn over `shown` pixels of the screen.
  pub fn get_item_density(&self, shown: u32) -> u32 {
    self.item_picture_density.map_or(shown, |most| most.min(shown))
  }
}
