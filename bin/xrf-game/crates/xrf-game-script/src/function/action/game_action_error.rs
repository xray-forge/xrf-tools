use std::error::Error;
use std::fmt::{self, Display, Formatter};

use xrf_game_definition::DefinitionFieldIssue;
use xrf_game_facts::FactError;
use xrf_game_inventory::InventoryRefusal;

use crate::event::event_error::EventError;
use crate::function::creature::creature_error::CreatureError;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;

/// Reason an action is not done; it then changes nothing. What is wrong with the call has a variant here, and what the
/// game does not take is the error of its domain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GameActionError {
  /// No action has the name.
  ActionNotFound {
    action: String,
    closest: Option<&'static str>,
  },
  /// The action is done to an object, and none is given.
  MissingObject,
  /// The action is about the world, and an object is given.
  UnexpectedObject,
  /// The entity that a definition names is not there now.
  EntityNotFound,
  /// The game has no object of the raw id.
  ObjectNotFound { object: u64 },
  /// The parameters do not read.
  Parameters(Vec<DefinitionFieldIssue>),
  /// The creature does not take the change.
  Creature(CreatureError),
  /// The event is not emitted.
  Event(EventError),
  /// The facts do not take the change.
  Fact(FactError),
  /// The inventory does not take the change.
  Inventory(InventoryRefusal),
  /// The state machine cannot start.
  StateMachine(StateMachineError),
}

impl Display for GameActionError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::ActionNotFound { action, closest: None } => write!(formatter, "no action is named '{action}'"),
      Self::ActionNotFound {
        action,
        closest: Some(closest),
      } => write!(formatter, "no action is named '{action}'; did you mean '{closest}'?"),
      Self::MissingObject => write!(formatter, "the action is done to an object: give its id"),
      Self::UnexpectedObject => write!(formatter, "the action is about the world and takes no object"),
      Self::EntityNotFound => write!(formatter, "the entity it names is not there"),
      Self::ObjectNotFound { object } => write!(formatter, "the game has no object {object}"),
      Self::Parameters(issues) => {
        for (index, DefinitionFieldIssue { path, message }) in issues.iter().enumerate() {
          let separator: &str = if index == 0 { "" } else { "; " };

          match path.as_str() {
            "" => write!(formatter, "{separator}{message}")?,
            path => write!(formatter, "{separator}parameter '{path}': {message}")?,
          }
        }

        Ok(())
      }
      Self::Creature(error) => error.fmt(formatter),
      Self::Event(error) => error.fmt(formatter),
      Self::Fact(error) => error.fmt(formatter),
      Self::Inventory(error) => error.fmt(formatter),
      Self::StateMachine(error) => error.fmt(formatter),
    }
  }
}

impl Error for GameActionError {}

impl From<CreatureError> for GameActionError {
  fn from(error: CreatureError) -> Self {
    Self::Creature(error)
  }
}

impl From<EventError> for GameActionError {
  fn from(error: EventError) -> Self {
    Self::Event(error)
  }
}

impl From<FactError> for GameActionError {
  fn from(error: FactError) -> Self {
    Self::Fact(error)
  }
}

impl From<InventoryRefusal> for GameActionError {
  fn from(error: InventoryRefusal) -> Self {
    Self::Inventory(error)
  }
}

impl From<StateMachineError> for GameActionError {
  fn from(error: StateMachineError) -> Self {
    Self::StateMachine(error)
  }
}
