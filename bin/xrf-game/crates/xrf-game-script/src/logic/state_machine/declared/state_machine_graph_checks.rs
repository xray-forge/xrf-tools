use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionLoader;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;
use crate::logic::state_machine::declared::state_machine_warnings::StateMachineWarnings;

/// Checks of every state machine's graph against all that starts one or enters a state.
pub struct StateMachineGraphChecks<'d> {
  pub state_machines: &'d StateMachineDefinitions,
  pub rules: &'d RuleDefinitions,
}

impl StateMachineGraphChecks<'_> {
  /// Warns of each state machine that nothing starts, each state nothing leads to, and each that nothing leaves without
  /// being final. The actions of every rule and state machine count, so it is skipped after a failure: what was
  /// refused may be what starts one or enters a state.
  pub fn check(&self, loader: &mut DefinitionLoader) {
    if loader.has_failures() {
      return;
    }

    self.warn_not_started(loader);

    let entries: Vec<&StateMachineEntry> = self
      .rules
      .list_actions()
      .map(|(_, action)| action)
      .chain(self.state_machines.list_actions().map(|(_, action)| action))
      .filter_map(GameActionCall::get_entry)
      .collect();

    for (_, state_machine) in self.state_machines.iter() {
      StateMachineWarnings {
        state_machine,
        entered: entries
          .iter()
          .filter(|entry| entry.state_machine == state_machine.name)
          .filter_map(|entry| entry.state.as_deref())
          .collect(),
      }
      .report(loader);
    }
  }

  /// Warns of each state machine that nothing starts: not the game's start, an action of a rule, nor a state machine
  /// that one of them starts.
  fn warn_not_started(&self, loader: &mut DefinitionLoader) {
    let mut started: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = self
      .state_machines
      .iter()
      .filter(|(_, state_machine)| state_machine.is_autostart)
      .map(|(_, state_machine)| state_machine.name.as_str())
      .chain(self.rules.list_actions().filter_map(|(_, action)| action.get_started()))
      .collect();

    // Followed from what starts by itself, so state machines that only start each other are found.
    while let Some(name) = open.pop() {
      if started.insert(name)
        && let Some(state_machine) = self
          .state_machines
          .find(name)
          .and_then(|id| self.state_machines.get(id))
      {
        open.extend(state_machine.list_started());
      }
    }

    for (_, state_machine) in self.state_machines.iter() {
      if !started.contains(state_machine.name.as_str()) {
        state_machine.form.push_warning(
          loader,
          &state_machine.name,
          if state_machine.template.is_some() {
            "never starts: start it by the action 'start_quest'"
          } else if state_machine.has_subject {
            "never starts: start it by the action 'start_state_machine' with an 'object'"
          } else {
            "never starts: write 'autostart = true', or start it by the action 'start_state_machine'"
          },
        );
      }
    }
  }
}
