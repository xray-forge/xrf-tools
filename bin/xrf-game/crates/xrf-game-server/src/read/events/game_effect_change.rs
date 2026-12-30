use serde::Serialize;
use xrf_game_effects::{EffectDefinitions, EffectEvent, EffectEventKind};
use xrf_game_objects::ObjectId;

use crate::read::effects::game_effect_source_reading::GameEffectSourceReading;
use crate::read::game_id_number::GameIdNumber;

/// Change of an effect on a creature, by the names of the game's definitions.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameEffectChange {
  /// Id of the creature, as `inspect` and `find` take it.
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub(crate) object_id: ObjectId,
  /// Change: `applied`, `replaced`, `expired` or `removed`.
  pub(crate) kind: &'static str,
  /// Name of the effect.
  pub(crate) effect: String,
  /// Cause of the effect that changed.
  #[serde(flatten)]
  pub(crate) source: GameEffectSourceReading,
}

impl GameEffectChange {
  /// Creates the change that `event` tells; `None` for an effect that `definitions` lack.
  pub(crate) fn of(event: &EffectEvent, definitions: &EffectDefinitions) -> Option<Self> {
    Some(Self {
      object_id: event.target,
      kind: match event.kind {
        EffectEventKind::Applied => "applied",
        EffectEventKind::Replaced => "replaced",
        EffectEventKind::Expired => "expired",
        EffectEventKind::Removed => "removed",
      },
      effect: String::from(definitions.get_name(event.effect)?),
      source: GameEffectSourceReading::of(&event.source),
    })
  }
}
