use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;

/// Piece of the world's logic that ran.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogicSource {
  Rule(RuleId),
  /// State machine that entered a state, with its subject if it runs for one.
  StateMachine {
    id: StateMachineInstanceId,
    /// State it left, or `None` as it starts for the first time.
    from: Option<String>,
    to: String,
  },
  /// Quest whose `objective` was done in `state`.
  Objective {
    id: StateMachineInstanceId,
    state: String,
    objective: String,
  },
}

impl LogicSource {
  /// Returns the name of the rule or the state machine, or `None` for one of other definitions.
  pub fn find_name<'d>(
    &self,
    rules: &'d RuleDefinitions,
    state_machines: &'d StateMachineDefinitions,
  ) -> Option<&'d str> {
    match self {
      Self::Rule(rule) => Some(&rules.get(*rule)?.name),
      Self::StateMachine { id, .. } | Self::Objective { id, .. } => Some(&state_machines.get(id.state_machine)?.name),
    }
  }

  /// Returns whether `other` is a run of the same rule or state machine, for whatever subject and state.
  pub(crate) fn is_of_same_definition(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Rule(rule), Self::Rule(other)) => rule == other,
      (
        Self::StateMachine { id, .. } | Self::Objective { id, .. },
        Self::StateMachine { id: other, .. } | Self::Objective { id: other, .. },
      ) => id.state_machine == other.state_machine,
      _ => false,
    }
  }

  /// Returns what ran with its name, as `rule 'alarm'`.
  pub(crate) fn describe(&self, rules: &RuleDefinitions, state_machines: &StateMachineDefinitions) -> String {
    let kind: &str = match self {
      Self::Rule(_) => "rule",
      Self::StateMachine { id, .. } | Self::Objective { id, .. } => state_machines
        .get(id.state_machine)
        .map_or(StateMachineForm::StateMachine, |declared| declared.form)
        .get_noun(),
    };

    format!("{kind} '{}'", self.find_name(rules, state_machines).unwrap_or_default())
  }
}
