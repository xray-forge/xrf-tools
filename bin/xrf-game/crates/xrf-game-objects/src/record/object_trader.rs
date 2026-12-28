use xray_spawn::AlifeClass;
use xrf_game_serialization::StateSerialize;

/// Trader row of stalkers, traders and the actor (`CSE_ALifeTraderAbstract`).
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ObjectTrader {
  /// Spawn profile (`character_profile`) the specific character is picked from.
  pub profile: String,
  /// Specific character id; `None` until picked.
  pub character: Option<String>,
  /// Rank; `None` until spawn or character sets one (`NO_RANK`).
  pub rank: Option<i32>,
  /// Reputation; `None` until spawn or character sets one (`NO_REPUTATION`).
  pub reputation: Option<i32>,
  /// Whether the trader's weapons reload without ammo while it lives (`eTraderFlagInfiniteAmmo`).
  pub is_infinite_ammo: bool,
}

impl ObjectTrader {
  /// Packet value meaning unset rank or reputation (`-type_max(int)`).
  pub const NO_VALUE: i32 = -i32::MAX;

  /// Packet trader flag of infinite ammo (`eTraderFlagInfiniteAmmo`).
  pub const INFINITE_AMMO_FLAG: u32 = 1;

  /// Reads a packet rank or reputation; `None` for `NO_VALUE`.
  pub fn read_value(value: i32) -> Option<i32> {
    (value != Self::NO_VALUE).then_some(value)
  }

  /// Returns whether a new trader of `class` has infinite ammo: only a stalker, as the constructor of
  /// `CSE_ALifeHumanStalker` sets.
  pub fn is_made_infinite_ammo(class: &AlifeClass) -> bool {
    matches!(class, AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker)
  }

  /// Returns whether objects of `class` have a trader row: stalkers, traders and the actor (`CSE_ALifeTraderAbstract`).
  pub fn is_of_class(class: &AlifeClass) -> bool {
    matches!(
      class,
      AlifeClass::SeStalker
        | AlifeClass::ClearSkySeStalker
        | AlifeClass::CseAlifeTrader
        | AlifeClass::SeActor
        | AlifeClass::ClearSkySeActor
    )
  }
}
