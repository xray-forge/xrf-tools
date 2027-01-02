use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::creature::creature_error::CreatureError;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Makes an online creature stagger, as enough hits do. Its entity must define how, which the player's does not.
#[derive(Clone, Copy, Debug, Definition)]
pub struct StaggerAction {}

impl GameAction for StaggerAction {
  const NAME: &'static str = "stagger";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let has_stagger: bool = api
      .context
      .objects
      .get_records()
      .get(subject)
      .is_some_and(|record| api.context.combat.staggers.contains_key(&record.entity));

    if !has_stagger {
      return Err(
        CreatureError::NeverStaggers {
          object: subject.get_raw(),
        }
        .into(),
      );
    }

    api.request(subject, |requests| requests.stagger = true)?;

    Ok(())
  }
}
