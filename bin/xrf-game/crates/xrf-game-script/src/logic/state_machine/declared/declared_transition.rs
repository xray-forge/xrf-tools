use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use xrf_game_expression::Condition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;

/// Transition of a state machine.
#[derive(Debug)]
pub struct DeclaredTransition {
  /// Name among those that leave the same state.
  pub name: String,
  /// State it leaves, or `None` for every state that is not final but the one it leads to.
  pub from: Option<String>,
  pub to: String,
  pub trigger: TransitionTrigger,
  pub condition: Option<Condition>,
  /// Of transitions that could be taken at once, one of a higher priority is.
  pub priority: u8,
  /// Actions run as it is taken, before those of the state it leads to.
  pub actions: Vec<GameActionCall>,
}

impl DeclaredTransition {
  /// Returns its path in the definition of its state machine.
  pub(crate) fn get_path(&self) -> String {
    match &self.from {
      Some(state) => format!("states.{state}.transitions.{}", self.name),
      None => format!("transitions.{}", self.name),
    }
  }

  /// Returns whether it leaves `state`, which is not final.
  ///
  /// One out of every state does not leave the state it leads to: it would enter that anew each tick while it holds.
  pub fn leaves(&self, state: &str) -> bool {
    match &self.from {
      Some(from) => from == state,
      None => self.to != state,
    }
  }
}

impl Serialize for DeclaredTransition {
  /// Writes the text of the condition, from which it was read.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut transition: S::SerializeStruct = serializer.serialize_struct("DeclaredTransition", 7)?;

    transition.serialize_field("name", &self.name)?;
    transition.serialize_field("from", &self.from)?;
    transition.serialize_field("to", &self.to)?;
    transition.serialize_field("trigger", &self.trigger)?;
    transition.serialize_field("condition", &self.condition.as_ref().map(Condition::get_text))?;
    transition.serialize_field("priority", &self.priority)?;
    transition.serialize_field("actions", &self.actions)?;
    transition.end()
  }
}
