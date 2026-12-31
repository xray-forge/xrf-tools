use std::error::Error;
use std::fmt::{self, Display, Formatter};

use xrf_game_definition::DefinitionFieldIssue;
use xrf_game_facts::FactError;
use xrf_game_inventory::InventoryRefusal;

use crate::logic::state_machine::run::state_machine_error::StateMachineError;

/// Reason an action is not done; it then changes nothing.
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
  /// The object is no creature.
  NotCreature { object: u64 },
  /// The creature is offline, where no system takes the request.
  Offline { object: u64 },
  /// Hits never stagger the creature.
  NeverStaggers { object: u64 },
  /// The tick has as many emitted events as it takes.
  TooManyEvents,
  /// No definition declares the event.
  EventNotFound { event: String },
  /// The state machine runs, or is to start already.
  AlreadyRunning { state_machine: String },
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

          write!(formatter, "{separator}'{path}' {message}")?;
        }

        Ok(())
      }
      Self::NotCreature { object } => write!(formatter, "object {object} is no creature"),
      Self::Offline { object } => write!(formatter, "creature {object} is offline"),
      Self::NeverStaggers { object } => {
        write!(
          formatter,
          "object {object} never staggers: its entity defines no stagger"
        )
      }
      Self::TooManyEvents => write!(formatter, "too many events are emitted this tick"),
      Self::EventNotFound { event } => write!(formatter, "no definition declares an event '{event}'"),
      Self::AlreadyRunning { state_machine } => write!(formatter, "state machine '{state_machine}' runs already"),
      Self::Fact(error) => error.fmt(formatter),
      Self::Inventory(error) => error.fmt(formatter),
      Self::StateMachine(error) => error.fmt(formatter),
    }
  }
}

impl Error for GameActionError {}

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
