use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::ExpressionEntity;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::event::declaration::event_kind::EventKind;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;

/// Cancels an emitted event that is not told yet, such as one with a `delay`. Every one that waits with this name and
/// this subject is cancelled; when none does, nothing happens. One whose time comes in this very tick is told all the
/// same.
#[derive(Clone, Debug, Definition)]
pub struct CancelEventAction {
  /// Event to cancel.
  pub event: DefinitionReference<EventKind>,
  /// Whom or what it is about. Left out for an event without a subject.
  pub subject: Option<ExpressionEntity>,
}

impl GameAction for CancelEventAction {
  const NAME: &'static str = "cancel_event";

  type Subject = ();

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::CancelledEvent(self.clone()))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    // One that left the game still tells which events to cancel.
    let subject: Option<ObjectId> = self
      .subject
      .as_ref()
      .map(|subject| api.find_entity(subject).ok_or(GameActionError::EntityNotFound))
      .transpose()?;

    api.cancel_event(self.event.get_name(), subject)?;

    Ok(())
  }
}
