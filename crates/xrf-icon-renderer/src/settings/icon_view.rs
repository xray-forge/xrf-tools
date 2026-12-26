use serde::{Deserialize, Serialize};
use xrf_item::{ItemCategory, ItemCells};
use xrf_setting_schema::SettingSchema;

use crate::settings::{ModelAxis, ModelRest, ModelShape};

/// Camera angle on a model, and its framing in the icon.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct IconView {
  /// Angle of the camera around the model, in degrees.
  #[setting(min = -180, max = 180)]
  pub yaw: f32,
  /// Angle of the camera above the model, in degrees.
  #[setting(min = -90, max = 90)]
  pub pitch: f32,
  /// Counter-clockwise rotation of the model in the picture, in degrees.
  #[setting(min = -180, max = 180)]
  pub roll: f32,
  /// Field of view in degrees; 0 is orthographic.
  #[setting(min = 0, max = 60)]
  pub field_of_view: f32,
  /// Share of the picture left empty along each edge.
  #[setting(min = 0, max = 0.25)]
  pub margin: f32,
}

impl IconView {
  /// Front quarter view of a weapon, with the muzzle to the right.
  pub const WEAPON: Self = Self::turned(112.0, 14.0);
  /// The same view of a blade, whose model points the other way; its point is to the right.
  pub const BLADE: Self = Self::turned(-68.0, 14.0);
  /// Side view of a long, flat model, such as a scope.
  pub const SIDE: Self = Self::turned(90.0, 0.0);
  /// Front view of an outfit or helmet whose model stands.
  pub const FRONT: Self = Self::turned(180.0, 10.0);
  /// Front view of an outfit or helmet whose model lies on its back: from above, slightly tilted to show its depth.
  pub const FRONT_UP: Self = Self::turned(180.0, 80.0);
  /// View from above and to the side, which shows the top and two sides of a small item.
  pub const SMALL: Self = Self::turned(30.0, 30.0);

  /// Columns per row from which cells are wide enough to lay a long model along them.
  const LONG_CELLS: u32 = 2;
  /// Degrees between the view of a long model and its side, which shows its depth, as in a weapon's view.
  const QUARTER: f32 = 22.0;
  /// Degrees above a long model that lies flat.
  const ABOVE: f32 = 60.0;

  /// Returns the default view of an item of `category` that takes `cells`.
  ///
  /// An outfit or helmet is seen from its front, whether the model stands or lies. In any category without a view of
  /// its own, a long model in wide cells is seen across its thinnest side and laid along them, as quest copies of guns
  /// are. `find_shape` is called only in these cases.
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
      _ if cells.columns >= cells.rows * Self::LONG_CELLS => Self::along(&find_shape()).unwrap_or(Self::SMALL),
      _ => Self::SMALL,
    }
  }

  /// Returns the view that lays a long model along wide cells, or `None` for a model that is not long.
  ///
  /// The view is a quarter off its thinnest side, from above when that side is its height, and rotated in the picture
  /// when the model stands upright. A model long in `z` and thin in `x`, as a gun is, gets the weapon view.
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
