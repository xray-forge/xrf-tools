use serde::Serialize;

/// An addon item that fits a weapon.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddon {
  /// The item's section (`scope_name`, `silencer_name`, `grenade_launcher_name`).
  pub section: String,
  /// Where its icon lies over the weapon's, from that one's top left corner, in pixels of a sheet with 50 to a cell.
  pub x: i32,
  pub y: i32,
}
