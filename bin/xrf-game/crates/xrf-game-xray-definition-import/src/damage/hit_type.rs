/// X-Ray hit type that immunities and armour give a number for, with the damage type it is imported as.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HitType {
  /// X-Ray's name of the type, which starts its config keys.
  pub key: &'static str,
  /// Name of the damage type.
  pub damage_type: &'static str,
}

impl HitType {
  /// Bullet, the one type that armour stops by its plates instead of a protection.
  pub(crate) const BULLET: Self = Self::new("fire_wound", "bullet");

  /// Every type (`CHitImmunity::LoadImmunities`), in the order of `EHitType`.
  pub(crate) const ALL: [Self; 9] = [
    Self::new("burn", "burn"),
    Self::new("shock", "shock"),
    Self::new("chemical_burn", "chemical"),
    Self::new("radiation", "radiation"),
    Self::new("telepatic", "psychic"),
    Self::new("wound", "cut"),
    Self::BULLET,
    Self::new("strike", "impact"),
    Self::new("explosion", "explosion"),
  ];

  const fn new(key: &'static str, damage_type: &'static str) -> Self {
    Self { key, damage_type }
  }
}
