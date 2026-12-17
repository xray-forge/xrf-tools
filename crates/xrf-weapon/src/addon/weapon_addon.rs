use serde::Serialize;
use xrf_math::Vector2d;

/// An addon item that fits a weapon.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddon {
  /// The item's section (`scope_name`, `silencer_name`, `grenade_launcher_name`).
  pub section: String,
  /// Where its icon lies over the weapon's, from that one's top left corner, in inventory cells.
  pub offset: Vector2d,
}
