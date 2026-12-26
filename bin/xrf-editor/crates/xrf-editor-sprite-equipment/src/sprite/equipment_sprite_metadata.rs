use serde::Serialize;
use xrf_sprite::{EquipmentSheetSize, EquipmentSprite};

use crate::sprite::{EquipmentSheetLocation, EquipmentSpriteOpen};

/// Description of an opened sheet for the page.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct EquipmentSpriteMetadata {
  /// Inputs of the opening, repeated by a reload.
  pub open: EquipmentSpriteOpen,
  /// Location of the sheet and its write target.
  pub location: EquipmentSheetLocation,
  /// Error of the configuration, when it was requested and could not be read.
  pub config_error: Option<String>,
  /// Sections with a slot on the sheet, in the order the configuration declares them.
  pub sprites: Vec<EquipmentSprite>,
  /// Pixels per grid cell, from the configuration or the engine's default.
  pub cell_size: u32,
  /// Size of the sheet in whole cells.
  pub size: EquipmentSheetSize,
  /// Whether a new sheet can be composed from the items.
  pub can_compose: bool,
}
