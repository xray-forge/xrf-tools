use serde::{Deserialize, Serialize};
use xrf_item::{ItemCategory, ItemCells};
use xrf_setting_schema::SettingSchema;

use crate::settings::{ModelAxis, ModelRest, ModelShape};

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
  /// Steeper, as most artefacts are discs and clusters lying flat, whose face is their top.
  pub const ARTEFACT: Self = Self::turned(30.0, 60.0);

  /// How many times as many columns as rows cells are for a long model in them to be laid along them.
  const LONG_CELLS: u32 = 2;
  /// Degrees a view along a long model stands off its side, so its depth shows: a weapon's quarter.
  const QUARTER: f32 = 22.0;
  /// Degrees a view along a long model lying flat stands above it.
  const ABOVE: f32 = 60.0;

  /// The view an item of `category` taking `cells` has until it is given another. What is worn is seen from its front,
  /// wherever that faces as its model rests; what is long, in cells as long, is seen across its thinnest side and laid
  /// along them, whatever its category, as quest copies of guns are. `find_shape` is asked only for those.
  pub fn of_item(category: ItemCategory, cells: ItemCells, find_shape: impl FnOnce() -> ModelShape) -> Self {
    match category {
      ItemCategory::Melee => Self::BLADE,
      ItemCategory::Pistols
      | ItemCategory::Shotguns
      | ItemCategory::Smg
      | ItemCategory::Rifles
      | ItemCategory::SniperRifles => Self::WEAPON,
      ItemCategory::WeaponAddons => Self::SIDE,
      ItemCategory::OutfitsLight | ItemCategory::OutfitsMedium | ItemCategory::OutfitsHeavy | ItemCategory::Helmets => {
        match find_shape().get_rest() {
          ModelRest::Standing => Self::FRONT,
          ModelRest::Lying => Self::FRONT_UP,
        }
      }
      ItemCategory::Artefacts => Self::ARTEFACT,
      _ if cells.columns >= cells.rows * Self::LONG_CELLS => Self::along(&find_shape()).unwrap_or(Self::SMALL),
      _ => Self::SMALL,
    }
  }

  /// The view laying a long model along wide cells: across its thinnest side a quarter off, from above where that side
  /// is its height, and turned on the picture where it stands upright. One long along `z` and thin across `x`, as a gun
  /// is, is seen as a weapon is.
  fn along(shape: &ModelShape) -> Option<Self> {
    let long: ModelAxis = shape.find_long_axis()?;

    Some(match (long, shape.get_thin_axis()) {
      (ModelAxis::Z, ModelAxis::Y) => Self::turned(90.0, Self::ABOVE),
      (ModelAxis::X, ModelAxis::Y) => Self::turned(0.0, Self::ABOVE),
      (ModelAxis::X, _) => Self::turned(Self::QUARTER, Self::WEAPON.pitch),
      (ModelAxis::Y, ModelAxis::Z) => Self {
        roll: 90.0,
        ..Self::turned(Self::QUARTER, Self::WEAPON.pitch)
      },
      (ModelAxis::Y, _) => Self {
        roll: 90.0,
        ..Self::WEAPON
      },
      (ModelAxis::Z, _) => Self::WEAPON,
    })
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
