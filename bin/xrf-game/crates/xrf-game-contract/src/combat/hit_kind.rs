/// What a hit does to a creature, `ALife::EHitType` in its order: which immunity weakens it and how
/// `CEntityCondition::ConditionHit` turns it into lost health.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum HitKind {
  Burn,
  Shock,
  ChemicalBurn,
  Radiation,
  Telepatic,
  Wound,
  /// A bullet's.
  FireWound,
  Strike,
  Explosion,
  /// Taken as a wound (`CEntityAlive::Hit`).
  Wound2,
  /// Weakened by the burn immunity.
  LightBurn,
}

impl HitKind {
  /// Every kind, in `EHitType`'s order.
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

  /// Returns the kind configs name `name` (`g_tfString2HitType`); `None` for a name of none.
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

  /// Returns its index in `EHitType`'s order.
  pub fn get_index(self) -> usize {
    self as usize
  }

  /// Returns the kind a creature takes it as: a second wound is a wound (`CEntityAlive::Hit`).
  pub fn get_taken(self) -> Self {
    match self {
      Self::Wound2 => Self::Wound,
      kind => kind,
    }
  }

  /// Returns the key of the immunity weakening it (`CHitImmunity::LoadImmunities`), a light burn the burn's.
  pub fn get_immunity_key(self) -> &'static str {
    match self {
      Self::Burn | Self::LightBurn => "burn_immunity",
      Self::Shock => "shock_immunity",
      Self::ChemicalBurn => "chemical_burn_immunity",
      Self::Radiation => "radiation_immunity",
      Self::Telepatic => "telepatic_immunity",
      Self::Wound | Self::Wound2 => "wound_immunity",
      Self::FireWound => "fire_wound_immunity",
      Self::Strike => "strike_immunity",
      Self::Explosion => "explosion_immunity",
    }
  }

  /// Returns the key of an outfit's or helmet's protection against it (`CCustomOutfit::Load`), a light burn the burn's;
  /// `None` for a bullet, which meets bone armour, and a second wound, which `Load` reads none for.
  pub fn get_protection_key(self) -> Option<&'static str> {
    match self {
      Self::Burn | Self::LightBurn => Some("burn_protection"),
      Self::Shock => Some("shock_protection"),
      Self::ChemicalBurn => Some("chemical_burn_protection"),
      Self::Radiation => Some("radiation_protection"),
      Self::Telepatic => Some("telepatic_protection"),
      Self::Wound => Some("wound_protection"),
      Self::Strike => Some("strike_protection"),
      Self::Explosion => Some("explosion_protection"),
      Self::FireWound | Self::Wound2 => None,
    }
  }

  /// Whether its lost health scales by the struck bone's hit scale, as `ConditionHit` multiplies burns and wounds.
  pub fn is_bone_scaled(self) -> bool {
    matches!(
      self,
      Self::Burn | Self::LightBurn | Self::FireWound | Self::Wound | Self::Wound2
    )
  }

  /// Whether it opens a wound, as `ConditionHit` leaves `add_wound` set only for wounds and explosions.
  pub fn is_wounding(self) -> bool {
    matches!(self, Self::Wound | Self::Wound2 | Self::FireWound | Self::Explosion)
  }

  /// Whether it takes health at all: radiation only adds to the radiation dose.
  pub fn is_harming(self) -> bool {
    self != Self::Radiation
  }
}
