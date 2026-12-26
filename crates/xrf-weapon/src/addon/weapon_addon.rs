use serde::Serialize;
use xrf_math::Vector2d;

/// An addon item that fits a weapon.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddon {
  /// Section of the item (`scope_name`, `silencer_name`, `grenade_launcher_name`).
  pub section: String,
  /// Offset of the addon's icon from the top-left corner of the weapon's icon, in inventory cells.
  pub offset: Vector2d,
}
