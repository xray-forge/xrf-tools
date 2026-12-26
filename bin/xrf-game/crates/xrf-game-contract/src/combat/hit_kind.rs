use serde::Serialize;

/// Kind of a hit, in the order of `ALife::EHitType`.
///
/// It selects the immunity that weakens the hit and how `CEntityCondition::ConditionHit` turns it into lost health.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HitKind {
  Burn,
  Shock,
  ChemicalBurn,
  Radiation,
  Telepatic,
  Wound,
  /// Wound by a bullet.
  FireWound,
  Strike,
  Explosion,
  /// Second wound kind, taken as [`Self::Wound`] (`CEntityAlive::Hit`).
  #[serde(rename = "wound_2")]
  Wound2,
  /// Light burn, weakened by the burn immunity.
  LightBurn,
}

impl HitKind {
  /// Every kind, in the order of `EHitType`.
  pub const ALL: [Self; 11] = [
    Self::Burn,
    Self::Shock,
    Self::ChemicalBurn,
    Self::Radiation,
    Self::Telepatic,
    Self::Wound,
    Self::FireWound,
    Self::Strike,
    Self::Explosion,
    Self::Wound2,
    Self::LightBurn,
  ];

  /// Returns the kind that configs call `name` (`g_tfString2HitType`), if any.
  pub fn find(name: &str) -> Option<Self> {
    Some(match name {
      "burn" => Self::Burn,
      "shock" => Self::Shock,
      "chemical_burn" => Self::ChemicalBurn,
      "radiation" => Self::Radiation,
      "telepatic" => Self::Telepatic,
      "wound" => Self::Wound,
      "fire_wound" => Self::FireWound,
      "strike" => Self::Strike,
      "explosion" => Self::Explosion,
      "wound_2" => Self::Wound2,
      "light_burn" => Self::LightBurn,
      _ => return None,
    })
  }

  /// Returns the kind's index in `EHitType`.
  pub fn get_index(self) -> usize {
    self as usize
  }

  /// Returns the kind a creature takes this one as: a second wound is a wound (`CEntityAlive::Hit`).
  pub fn get_taken(self) -> Self {
    match self {
      Self::Wound2 => Self::Wound,
      kind => kind,
    }
  }

  /// Returns whether the hit scale of the bone applies to the lost health, as `ConditionHit` does for burns and wounds.
  pub fn is_bone_scaled(self) -> bool {
    matches!(
      self,
      Self::Burn | Self::LightBurn | Self::FireWound | Self::Wound | Self::Wound2
    )
  }

  /// Returns whether the hit opens a wound. `ConditionHit` leaves `add_wound` set only for wounds and explosions.
  pub fn is_wounding(self) -> bool {
    matches!(self, Self::Wound | Self::Wound2 | Self::FireWound | Self::Explosion)
  }

  /// Returns whether the hit takes health. Radiation only adds to the radiation dose.
  pub fn is_harming(self) -> bool {
    self != Self::Radiation
  }
}
