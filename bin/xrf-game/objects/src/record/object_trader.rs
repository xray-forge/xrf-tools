use xrf_spawn::AlifeClass;

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// A trader's row in the traders table: who a stalker, a trader or the actor is (`CSE_ALifeTraderAbstract`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjectTrader {
  /// The profile it is spawned with, `character_profile`, which picks its specific character.
  pub profile: String,
  /// The specific character it is, by id, none until one is picked.
  pub character: Option<String>,
  /// Its rank, none until its spawn or its character gives one (`NO_RANK`).
  pub rank: Option<i32>,
  /// Its reputation, none until its spawn or its character gives one (`NO_REPUTATION`).
  pub reputation: Option<i32>,
}

impl StateDigest for ObjectTrader {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      profile,
      character,
      rank,
      reputation,
    } = self;

    profile.digest(hasher);
    character.digest(hasher);
    rank.digest(hasher);
    reputation.digest(hasher);
  }
}

impl ObjectTrader {
  /// The value a packet's rank or reputation holds for none, `NO_RANK` and `NO_REPUTATION` (`-type_max(int)`).
  pub const NO_VALUE: i32 = -i32::MAX;

  /// A rank or reputation as a packet writes it, none for `NO_VALUE`.
  pub fn read_value(value: i32) -> Option<i32> {
    (value != Self::NO_VALUE).then_some(value)
  }

  /// Whether an object of `class` has a trader part, and so a row in the traders table: a stalker, a trader or the
  /// actor (`CSE_ALifeTraderAbstract` among its bases).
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
