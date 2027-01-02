use xrf_game_objects::EntityName;

use crate::function::world::cancel_event_action::CancelEventAction;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::function::world::start_quest_action::StartQuestAction;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;

/// What an action needs the definition it names to be, beyond its being declared.
#[derive(Clone, Debug)]
pub enum GameActionRequirement {
  /// State machine with the state it is to enter.
  State(StateMachineEntry),
  /// Quest that it starts, with the values it gives.
  Quest(StartQuestAction),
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

impl GameActionRequirement {
  /// Returns the entity that it is about, if it is about one.
  pub(crate) fn get_entity(&self) -> Option<&EntityName> {
    match self {
      Self::Item(entity) | Self::Creature(entity) | Self::Projectile(entity) | Self::Explosive(entity) => Some(entity),
      Self::State(_) | Self::Quest(_) | Self::Event(_) | Self::CancelledEvent(_) => None,
    }
  }

  /// Returns the requirement as one of `entity`, if it is about one.
  pub(crate) fn with_entity(&self, entity: EntityName) -> Self {
    match self {
      Self::Item(_) => Self::Item(entity),
      Self::Creature(_) => Self::Creature(entity),
      Self::Projectile(_) => Self::Projectile(entity),
      Self::Explosive(_) => Self::Explosive(entity),
      Self::State(_) | Self::Quest(_) | Self::Event(_) | Self::CancelledEvent(_) => self.clone(),
    }
  }
}
