use xrf_game_objects::{ObjectId, ObjectMagazine};
use xrf_game_serialization::StateSerialize;

/// Attack of a drawn weapon that the trigger fires. xray16: `CWeaponMagazinedWGrenade::m_bGrenadeMode`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, StateSerialize)]
pub enum WeaponAttack {
  /// Weapon's own.
  #[default]
  #[state(tag = 0)]
  Primary,
  /// Second attack built into the weapon.
  #[state(tag = 1)]
  BuiltIn,
  /// Second attack of an attachment fitted in the weapon.
  #[state(tag = 2)]
  Fitted(ObjectId),
}

impl WeaponAttack {
  /// Returns whether it is a second attack.
  pub fn is_second(self) -> bool {
    self != Self::Primary
  }

  /// Returns the item whose condition and magazine it has: `weapon`, or the attachment with this attack.
  pub fn get_source(self, weapon: ObjectId) -> ObjectId {
    match self {
      Self::Primary | Self::BuiltIn => weapon,
      Self::Fitted(attachment) => attachment,
    }
  }

  /// Returns the magazine of `weapon` that it fires from.
  pub fn get_magazine(self, weapon: ObjectId) -> ObjectMagazine {
    ObjectMagazine {
      item: self.get_source(weapon),
      is_secondary: self == Self::BuiltIn,
    }
  }

  /// Returns the item whose attachments act on it, as a scope or a silencer does; `None` for a built in one, which
  /// nothing is fitted to.
  pub fn get_fitted_item(self, weapon: ObjectId) -> Option<ObjectId> {
    (self != Self::BuiltIn).then(|| self.get_source(weapon))
  }
}
