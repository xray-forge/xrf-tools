use xrf_collections::BTreeSet;

use crate::weapon::firearm_class::FirearmClass;
use crate::weapon::weapon_hud_look::WeaponHudLook;

/// Needs of a tree's weapons from one hud section.
#[derive(Clone, Debug)]
pub(crate) struct WeaponHudUse {
  /// Class of the first gun that it draws; `None` for a weapon that is no gun.
  pub(crate) class: Option<FirearmClass>,
  /// Looks to write.
  pub(crate) looks: BTreeSet<WeaponHudLook>,
}
