use std::error::Error;
use std::fmt::{self, Display, Formatter};

use xrf_error::XrfError;
use xrf_game_attributes::AttributeError;
use xrf_game_ballistics::ExplosionError;
use xrf_game_body::BoneError;
use xrf_game_definition::DefinitionFieldIssue;
use xrf_game_facts::FactError;
use xrf_game_inventory::InventoryError;
use xrf_game_navigation::PatrolError;

use crate::api::spawn_error::SpawnError;
use crate::event::event_error::EventError;
use crate::function::creature::creature_error::CreatureError;
use crate::logic::state_machine::run::state_machine_error::StateMachineError;

/// Reason an action is not done; it then changes nothing. What is wrong with the call has a variant here, and what the
/// game does not take is the error of its domain.
#[derive(Clone, Debug, PartialEq)]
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
  /// The object that the call names is not there now.
  ObjectNotFound,
  /// The value that the call reads is none now, such as a fact that names no definition.
  ValueNotFound,
  /// The text of the object it is done to names no object, for this reason.
  Object(String),
  /// The parameters do not read.
  Parameters(Vec<DefinitionFieldIssue>),
  /// No definition of the kind has the name.
  DefinitionNotFound { kind: &'static str, name: String },
  /// The attribute cannot be set.
  Attribute(AttributeError),
  /// The creature has no such bone.
  Bone(BoneError),
  /// The creature does not take the change.
  Creature(CreatureError),
  /// The event is not emitted.
  Event(EventError),
  /// The explosion does not go off.
  Explosion(ExplosionError),
  /// The facts do not take the change.
  Fact(FactError),
  /// The inventory does not take the change.
  Inventory(InventoryError),
  /// The patrol walk does not start or end.
  Patrol(PatrolError),
  /// The object is not created.
  Spawn(SpawnError),
  /// The state machine cannot start or enter the state.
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
      Self::MissingObject => write!(formatter, "the action is done to an object: name it"),
      Self::UnexpectedObject => write!(formatter, "the action is about the world and takes no object"),
      Self::ObjectNotFound => write!(formatter, "the object it names is not there"),
      Self::ValueNotFound => write!(formatter, "the value it reads is none"),
      Self::Object(problem) => formatter.write_str(problem),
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
      Self::DefinitionNotFound { kind, name } => write!(formatter, "no definition declares the {kind} '{name}'"),
      Self::Attribute(error) => error.fmt(formatter),
      Self::Bone(error) => error.fmt(formatter),
      Self::Creature(error) => error.fmt(formatter),
      Self::Event(error) => error.fmt(formatter),
      Self::Explosion(error) => error.fmt(formatter),
      Self::Fact(error) => error.fmt(formatter),
      Self::Inventory(error) => error.fmt(formatter),
      Self::Patrol(error) => error.fmt(formatter),
      Self::Spawn(error) => error.fmt(formatter),
      Self::StateMachine(error) => error.fmt(formatter),
    }
  }
}

impl Error for GameActionError {}

impl From<AttributeError> for GameActionError {
  fn from(error: AttributeError) -> Self {
    Self::Attribute(error)
  }
}

impl From<BoneError> for GameActionError {
  fn from(error: BoneError) -> Self {
    Self::Bone(error)
  }
}

impl From<GameActionError> for XrfError {
  /// Lets a script's handler fail by an action it ran.
  fn from(error: GameActionError) -> Self {
    Self::invalid(error.to_string())
  }
}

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

impl From<ExplosionError> for GameActionError {
  fn from(error: ExplosionError) -> Self {
    Self::Explosion(error)
  }
}

impl From<FactError> for GameActionError {
  fn from(error: FactError) -> Self {
    Self::Fact(error)
  }
}

impl From<InventoryError> for GameActionError {
  fn from(error: InventoryError) -> Self {
    Self::Inventory(error)
  }
}

impl From<PatrolError> for GameActionError {
  fn from(error: PatrolError) -> Self {
    Self::Patrol(error)
  }
}

impl From<SpawnError> for GameActionError {
  fn from(error: SpawnError) -> Self {
    Self::Spawn(error)
  }
}

impl From<StateMachineError> for GameActionError {
  fn from(error: StateMachineError) -> Self {
    Self::StateMachine(error)
  }
}
