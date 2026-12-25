/// A key of an X-Ray config that changes one attribute of whoever uses the item.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AttributeKey {
  /// X-Ray's key.
  pub key: &'static str,
  /// The game's name of the attribute.
  pub attribute: &'static str,
  /// Whether the attribute falls by the key's value rather than rises.
  pub is_lowered: bool,
}

impl AttributeKey {
  /// What a use changes at once (`SMedicineInfluenceValues`), in the order X-Ray applies it.
  pub(crate) const INFLUENCES: [Self; 6] = [
    Self::raises("eat_health", "health"),
    Self::raises("eat_power", "power"),
    Self::raises("eat_satiety", "satiety"),
    Self::raises("eat_radiation", "radiation"),
    Self::raises(Self::WOUNDS, "wounds"),
    Self::raises("eat_alcohol", "alcohol"),
  ];

  /// The share of each wound a use closes, which X-Ray holds to 0..1.
  pub(crate) const WOUNDS: &'static str = "wounds_heal_perc";

  /// What a use raises for a while (`ef_boosters_section_names`), as `CActorCondition::BoostParameters` adds it: an
  /// immunity's booster lowers the factor its hits are taken by.
  pub(crate) const BOOSTERS: [Self; 17] = [
    Self::raises("boost_health_restore", "health_restore"),
    Self::raises("boost_power_restore", "power_restore"),
    Self::raises("boost_radiation_restore", "radiation_decay"),
    Self::raises("boost_bleeding_restore", "wounds_healing"),
    Self::raises("boost_max_weight", "carry_weight"),
    Self::raises("boost_radiation_protection", "protection_radiation"),
    Self::raises("boost_telepat_protection", "protection_telepatic"),
    Self::raises("boost_chemburn_protection", "protection_chemical_burn"),
    Self::lowers("boost_burn_immunity", "immunity_burn"),
    Self::lowers("boost_shock_immunity", "immunity_shock"),
    Self::lowers("boost_radiation_immunity", "immunity_radiation"),
    Self::lowers("boost_telepat_immunity", "immunity_telepatic"),
    Self::lowers("boost_chemburn_immunity", "immunity_chemical_burn"),
    Self::lowers("boost_explosion_immunity", "immunity_explosion"),
    Self::lowers("boost_strike_immunity", "immunity_strike"),
    Self::lowers("boost_fire_wound_immunity", "immunity_fire_wound"),
    Self::lowers("boost_wound_immunity", "immunity_wound"),
  ];

  const fn raises(key: &'static str, attribute: &'static str) -> Self {
    Self {
      key,
      attribute,
      is_lowered: false,
    }
  }

  const fn lowers(key: &'static str, attribute: &'static str) -> Self {
    Self {
      key,
      attribute,
      is_lowered: true,
    }
  }

  /// Returns what a `value` of the key adds to the attribute.
  pub(crate) fn get_amount(&self, value: f32) -> f32 {
    if self.is_lowered { -value } else { value }
  }
}
