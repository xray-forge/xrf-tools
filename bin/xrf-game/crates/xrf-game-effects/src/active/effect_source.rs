use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_serialization::StateSerialize;

/// Cause of an effect on a creature, by which the effects of one cause are found and removed again, like the source of
/// Unreal's `FGameplayEffectContext`.
///
/// Object ids are never given out again, so a cause that is gone is never taken for another.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub enum EffectSource {
  /// Use of the item `item`, made from `entity`. A spent item is gone while its effects last.
  #[state(tag = 0)]
  Item {
    #[state(required)]
    item: ObjectId,
    #[state(required)]
    entity: EntityName,
  },
  /// Command given to the game, as from its console.
  #[state(tag = 1)]
  Command,
}
