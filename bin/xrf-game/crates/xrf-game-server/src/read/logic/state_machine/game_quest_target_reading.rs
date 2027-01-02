use serde::Serialize;
use xrf_game_objects::ObjectId;
use xrf_game_script::QuestTarget;
use xrf_game_state::GameState;

/// Object that a quest leads the player to, as tools show it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameQuestTargetReading {
  /// Fact or story id that names it, as written.
  pub name: String,
  /// Id of the object, or `None` while the game has none.
  pub object: Option<u64>,
}

impl GameQuestTargetReading {
  pub(crate) fn read(target: &QuestTarget, state: &GameState) -> Self {
    Self {
      name: String::from(target.get_name()),
      object: target
        .find(&state.progress.facts, &state.world.objects)
        .map(ObjectId::get_raw),
    }
  }

  /// Describes the target: `zat_guide, object 7327`.
  pub fn describe(&self) -> String {
    match self.object {
      Some(object) => format!("{}, object {object}", self.name),
      None => format!("{}, no object now", self.name),
    }
  }
}
