use serde::Serialize;
use xrf_sprite::{EquipmentSheetSize, EquipmentSprite};

use crate::sprite::{EquipmentSheetLocation, EquipmentSpriteOpen};

/// Everything the editor is told about one opened sheet.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSpriteMetadata {
  /// What this open was asked to read, so a reload repeats the request rather than a reconstruction of it.
  pub open: EquipmentSpriteOpen,
  /// Which copy of the sheet this is, and whether anything can write to it.
  pub location: EquipmentSheetLocation,
  /// Why the configuration was not read, when it was asked for and could not be.
  pub config_error: Option<String>,
  /// Every section occupying a slot on the sheet, in the order the configuration declares them.
  pub sprites: Vec<EquipmentSprite>,
  /// Pixels a grid cell spans on the sheet, as the configuration declares it or as every X-Ray engine reads it.
  pub cell_size: u32,
  /// The sheet file's whole cells.
  pub size: EquipmentSheetSize,
  /// Whether a new sheet can be made from the items it shows.
  pub can_compose: bool,
}
