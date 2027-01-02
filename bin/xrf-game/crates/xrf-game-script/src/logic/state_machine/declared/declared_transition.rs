use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use xrf_game_expression::Condition;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::quest::quest_reward::QuestReward;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;

/// Transition of a state machine.
#[derive(Debug)]
pub struct DeclaredTransition {
  /// Name among those that leave the same state.
  pub name: String,
  /// State it leaves, or `None` for every state that is not final but the one it leads to, and `spared`.
  pub from: Option<String>,
  /// State that one out of every state does not leave either: that of a quest before it starts.
  pub spared: Option<String>,
  /// Objective that it completes, which leaves the quest in its state, or `None` for one that enters `to`.
  pub objective: Option<String>,
  pub to: String,
  pub trigger: TransitionTrigger,
  pub condition: Option<Condition>,
  /// Of transitions that could be taken at once, one of a higher priority is.
  pub priority: u8,
  /// What a quest pays as it is taken, or `None` for what the state it leads to pays.
  pub rewards: Option<Vec<QuestReward>>,
  /// Actions run as it is taken, before those of the state it leads to.
  pub actions: Vec<GameActionCall>,
}

impl DeclaredTransition {
  /// Returns its path in the definition of its state machine, which has the `form`.
  pub fn get_path(&self, form: StateMachineForm) -> String {
    match (&self.objective, &self.trigger, &self.from) {
      (Some(objective), _, Some(state)) => format!("states.{state}.objectives.{objective}.done"),
      (_, TransitionTrigger::Deadline(_), _) => String::from(TransitionTrigger::DEADLINE),
      (_, TransitionTrigger::Objectives, Some(state)) => format!("states.{state}.next"),
      _ => format!("{}.{}", form.get_transitions_path(self.from.as_deref()), self.name),
    }
  }

  /// Returns whether it is evaluated as the state it leaves is entered, and not only by what wakes it later. So is an
  /// objective whose condition may hold already, whatever it waits for but an event or a time in the state.
  pub(crate) fn is_judged_on_entry(&self) -> bool {
    match self.trigger {
      // It may have passed in the tick that entered the state.
      TransitionTrigger::Condition | TransitionTrigger::Deadline(_) => true,
      TransitionTrigger::Changed(_) | TransitionTrigger::Interval(_) => {
        self.objective.is_some() && self.condition.is_some()
      }
      TransitionTrigger::After(_) | TransitionTrigger::Event(_) | TransitionTrigger::Objectives => false,
    }
  }

  /// Returns the path of the state it leads to, as [`Self::get_path`] does its own.
  pub(crate) fn get_target_path(&self, form: StateMachineForm) -> String {
    match self.trigger {
      TransitionTrigger::Objectives => self.get_path(form),
      _ => format!("{}.to", self.get_path(form)),
    }
  }

  /// Returns whether it leaves `state`, which is not final.
  ///
  /// One out of every state does not leave the state it leads to: it would enter that anew each tick while it holds.
  pub fn leaves(&self, state: &str) -> bool {
    match &self.from {
      Some(from) => from == state,
      None => self.to != state && self.spared.as_deref() != Some(state),
    }
  }
}

impl Serialize for DeclaredTransition {
  /// Writes the text of the condition, from which it was read.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let mut transition: S::SerializeStruct = serializer.serialize_struct("DeclaredTransition", 10)?;

    transition.serialize_field("name", &self.name)?;
    transition.serialize_field("from", &self.from)?;
    transition.serialize_field("spared", &self.spared)?;
    transition.serialize_field("objective", &self.objective)?;
    transition.serialize_field("to", &self.to)?;
    transition.serialize_field("trigger", &self.trigger)?;
    transition.serialize_field("condition", &self.condition.as_ref().map(Condition::get_text))?;
    transition.serialize_field("priority", &self.priority)?;
    transition.serialize_field("rewards", &self.rewards)?;
    transition.serialize_field("actions", &self.actions)?;
    transition.end()
  }
}
