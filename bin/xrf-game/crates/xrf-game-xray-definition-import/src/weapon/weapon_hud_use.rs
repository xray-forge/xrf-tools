use xrf_collections::BTreeSet;

use crate::weapon::firearm_class::FirearmClass;
use crate::weapon::weapon_hud_look::WeaponHudLook;

/// What the guns of a tree need of one hud section.
#[derive(Clone, Debug)]
pub(crate) struct WeaponHudUse {
  /// Class of the first gun that it draws.
  pub(crate) class: FirearmClass,
  /// Looks to write.
  pub(crate) looks: BTreeSet<WeaponHudLook>,
}
