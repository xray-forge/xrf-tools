use xrf_game_objects::EntityName;

use crate::function::world::cancel_event_action::CancelEventAction;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;

/// What an action needs the definition it names to be, beyond its being declared.
#[derive(Clone, Debug)]
pub enum GameActionRequirement {
  /// State machine with the state it is to enter.
  State(StateMachineEntry),
  /// Event of a definition, with the fields that the action gives.
  Event(EmitEventAction),
  /// Event of a definition that it cancels, for the subject it gives.
  CancelledEvent(CancelEventAction),
  /// Entity that is an item.
  Item(EntityName),
  /// Entity that is a monster or a stalker.
  Creature(EntityName),
  /// Entity that flies.
  Projectile(EntityName),
  /// Entity that has an explosion.
  Explosive(EntityName),
}
