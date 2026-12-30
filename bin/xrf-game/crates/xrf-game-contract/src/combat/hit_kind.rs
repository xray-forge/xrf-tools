use serde::Serialize;

/// Kind of a hit, in the order of `ALife::EHitType`.
///
/// It names the damage type that says what the hit does, and the knockback reads it by itself.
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
  /// Second wound kind, of the same damage type as [`Self::Wound`] (`CEntityAlive::Hit`).
  #[serde(rename = "wound_2")]
  Wound2,
  /// Light burn, of the same damage type as [`Self::Burn`].
  LightBurn,
}

impl HitKind {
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

  /// Returns the name under which definitions declare the damage type of the hit.
  pub fn get_damage_type(self) -> &'static str {
    match self {
      Self::Burn | Self::LightBurn => "burn",
      Self::Shock => "shock",
      Self::ChemicalBurn => "chemical",
      Self::Radiation => "radiation",
      Self::Telepatic => "psychic",
      Self::Wound | Self::Wound2 => "cut",
      Self::FireWound => "bullet",
      Self::Strike => "impact",
      Self::Explosion => "explosion",
    }
  }
}
