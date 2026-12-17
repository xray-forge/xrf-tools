use serde::{Deserialize, Serialize};
use xrf_item::ItemCategory;
use xrf_setting_schema::SettingSchema;

use crate::settings::ModelRest;

/// How a model is turned towards an icon's viewer, and how it fills the picture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct IconView {
  /// Degrees the viewer stands around the model.
  #[setting(min = -180, max = 180)]
  pub yaw: f32,
  /// Degrees the viewer stands above it.
  #[setting(min = -90, max = 90)]
  pub pitch: f32,
  /// Degrees it is turned counter-clockwise on the picture.
  #[setting(min = -180, max = 180)]
  pub roll: f32,
  /// Degrees of the lens, zero for parallel rays.
  #[setting(min = 0, max = 60)]
  pub field_of_view: f32,
  /// The share of the picture kept empty along each edge.
  #[setting(min = 0, max = 0.25)]
  pub margin: f32,
}

impl IconView {
  /// A front quarter of a weapon lying along its model's length, its muzzle to the right.
  pub const WEAPON: Self = Self::turned(112.0, 14.0);
  /// The same quarter of a blade, whose model lies the other way round: its point to the right.
  pub const BLADE: Self = Self::turned(-68.0, 14.0);
  /// The side of what is long and flat, as a scope is.
  pub const SIDE: Self = Self::turned(90.0, 0.0);
  /// The front of what is worn, where its model stands.
  pub const FRONT: Self = Self::turned(180.0, 10.0);
  /// The same front where the model lies on its back: from above, a little off upright to keep its depth.
  pub const FRONT_UP: Self = Self::turned(180.0, 80.0);
  /// Three quarters from above, which shows a small thing's top and two sides.
  pub const SMALL: Self = Self::turned(30.0, 30.0);

  /// The view an item of `category` has until it is given another. What is worn is seen from its front, wherever that
  /// faces as its model rests: `find_rest` is asked for nothing else.
  pub fn of_category(category: ItemCategory, find_rest: impl FnOnce() -> ModelRest) -> Self {
    match category {
      ItemCategory::Melee => Self::BLADE,
      ItemCategory::Pistols
      | ItemCategory::Shotguns
      | ItemCategory::Smg
      | ItemCategory::Rifles
      | ItemCategory::SniperRifles => Self::WEAPON,
      ItemCategory::WeaponAddons => Self::SIDE,
      ItemCategory::OutfitsLight | ItemCategory::OutfitsMedium | ItemCategory::OutfitsHeavy | ItemCategory::Helmets => {
        match find_rest() {
          ModelRest::Standing => Self::FRONT,
          ModelRest::Lying => Self::FRONT_UP,
        }
      }
      _ => Self::SMALL,
    }
  }

  const fn turned(yaw: f32, pitch: f32) -> Self {
    Self {
      yaw,
      pitch,
      roll: 0.0,
      field_of_view: 24.0,
      margin: 0.04,
    }
  }
}

impl Default for IconView {
  fn default() -> Self {
    Self::WEAPON
  }
}
