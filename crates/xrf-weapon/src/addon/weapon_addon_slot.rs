use serde::Serialize;

use crate::addon::{WeaponAddon, WeaponAddonBone, WeaponAddonKind, WeaponAddonStatus};

/// A weapon's place for one kind of addon.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddonSlot {
  pub kind: WeaponAddonKind,
  pub status: WeaponAddonStatus,
  /// The items that fit, in the config's order; none but for [`WeaponAddonStatus::Attachable`].
  pub addons: Vec<WeaponAddon>,
  /// The bones of the weapon's model it shows or hides, whether or not the model has them.
  pub bones: Vec<WeaponAddonBone>,
}
