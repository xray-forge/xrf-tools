use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_condition::GameCondition;
use crate::logic::wake::world_read::WorldRead;

/// Whether a creature is inside a volume of the played level, such as a quest zone or a smart terrain. False for an
/// object that is no creature, and for a creature that is offline.
#[derive(Clone, Debug, Definition)]
pub struct InVolumeCondition {
  /// Name the volume's object has in the level.
  pub volume: String,
}

impl GameCondition for InVolumeCondition {
  const NAME: &'static str = "in_volume";

  type Subject = ObjectId;

  fn get_read(&self) -> GameFunctionRead {
    GameFunctionRead::Tracked(WorldRead::of_volume(&self.volume))
  }

  fn holds(&self, context: &GameQueryContext<'_>, subject: ObjectId) -> bool {
    context
      .volumes
      .list_volumes(subject)
      .filter_map(|volume| context.objects.get_records().get(volume))
      .any(|record| record.name.eq_ignore_ascii_case(&self.volume))
  }
}
