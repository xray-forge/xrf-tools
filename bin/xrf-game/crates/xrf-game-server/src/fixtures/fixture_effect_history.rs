use xrf_game_effects::EffectSource;
use xrf_game_objects::{EntityName, ObjectId};

use crate::read::effects::game_effect_source_reading::GameEffectSourceReading;
use crate::read::events::game_effect_change::GameEffectChange;
use crate::read::events::game_effect_history::GameEffectHistory;

/// Creates a history in which creature 1 has `load` of a vodka from tick 10 to 210, and creature 2 has `hunger` of a
/// command from tick 20 to 30.
pub fn effect_history() -> GameEffectHistory {
  let vodka: EffectSource = EffectSource::Item {
    item: ObjectId::of_index(12),
    entity: EntityName::new("vodka"),
  };
  let mut history: GameEffectHistory = GameEffectHistory::default();

  for (tick, creature, kind, effect, source) in [
    (10, 1, "applied", "load", &vodka),
    (20, 2, "applied", "hunger", &EffectSource::Command),
    (30, 2, "removed", "hunger", &EffectSource::Command),
    (210, 1, "expired", "load", &vodka),
  ] {
    history.keep(
      tick,
      GameEffectChange {
        object_id: ObjectId::of_index(creature),
        kind,
        effect: String::from(effect),
        source: GameEffectSourceReading::of(source),
      },
    );
  }

  history
}
