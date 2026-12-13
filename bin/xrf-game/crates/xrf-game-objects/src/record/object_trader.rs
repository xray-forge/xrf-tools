use xrf_spawn::AlifeClass;

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Trader row of stalkers, traders and the actor (`CSE_ALifeTraderAbstract`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjectTrader {
  /// Spawn profile (`character_profile`), which picks the specific character.
  pub profile: String,
  /// Specific character id; `None` until picked.
  pub character: Option<String>,
  /// Rank; `None` until spawn or character sets one (`NO_RANK`).
  pub rank: Option<i32>,
  /// Reputation; `None` until spawn or character sets one (`NO_REPUTATION`).
  pub reputation: Option<i32>,
  /// Whether its weapons reload from nothing while it lives (`eTraderFlagInfiniteAmmo`).
  pub is_infinite_ammo: bool,
}

impl StateDigest for ObjectTrader {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      profile,
      character,
      rank,
      reputation,
      is_infinite_ammo,
    } = self;

    profile.digest(hasher);
    character.digest(hasher);
    rank.digest(hasher);
    reputation.digest(hasher);
    is_infinite_ammo.digest(hasher);
  }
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

  /// Returns whether a new trader of `class` reloads from nothing: a stalker, as `CSE_ALifeHumanStalker`'s constructor
  /// sets, and not a trader or the actor (`CSE_ALifeTraderAbstract`'s).
  pub fn is_made_infinite_ammo(class: &AlifeClass) -> bool {
    matches!(class, AlifeClass::SeStalker | AlifeClass::ClearSkySeStalker)
  }

  /// Returns whether `class` has a trader part and row: stalkers, traders and the actor (`CSE_ALifeTraderAbstract`).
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
