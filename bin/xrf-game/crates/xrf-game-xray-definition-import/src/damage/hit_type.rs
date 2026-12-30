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

  /// Strike of a monster's body.
  pub(crate) const WOUND: Self = Self::new("wound", "cut");

  /// Hard landing.
  pub(crate) const STRIKE: Self = Self::new("strike", "impact");

  /// Hard landing on burning ground.
  pub(crate) const RADIATION: Self = Self::new("radiation", "radiation");

  /// Names that hits have beside those of [`Self::ALL`], each with its damage type.
  const OTHERS: [Self; 3] = [
    Self::new("light_burn", "burn"),
    Self::new("wound_2", "cut"),
    Self::new("physic_strike", "impact"),
  ];

  /// Every type (`CHitImmunity::LoadImmunities`), in the order of `EHitType`.
  pub(crate) const ALL: [Self; 9] = [
    Self::new("burn", "burn"),
    Self::new("shock", "shock"),
    Self::new("chemical_burn", "chemical"),
    Self::RADIATION,
    Self::new("telepatic", "psychic"),
    Self::WOUND,
    Self::BULLET,
    Self::STRIKE,
    Self::new("explosion", "explosion"),
  ];

  /// Returns the type that a config calls `key`, in any case (`g_tfString2HitType`), if any.
  pub(crate) fn find(key: &str) -> Option<Self> {
    Self::ALL
      .into_iter()
      .chain(Self::OTHERS)
      .find(|hit_type| hit_type.key.eq_ignore_ascii_case(key))
  }

  const fn new(key: &'static str, damage_type: &'static str) -> Self {
    Self { key, damage_type }
  }
}
