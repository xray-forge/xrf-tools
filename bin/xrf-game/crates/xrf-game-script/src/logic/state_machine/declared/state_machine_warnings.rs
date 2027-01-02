use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionLoader;

use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;

/// Warnings of what one state machine's graph never does, which count the actions that enter its states from outside.
pub(crate) struct StateMachineWarnings<'m> {
  pub(crate) state_machine: &'m DeclaredStateMachine,
  /// States that actions enter.
  pub(crate) entered: Vec<&'m str>,
}

impl<'m> StateMachineWarnings<'m> {
  /// Warns of each state that nothing leads to, each that nothing leaves and that is not final, and each transition
  /// that another is always taken before.
  pub(crate) fn report(&self, loader: &mut DefinitionLoader) {
    let reached: BTreeSet<&str> = self.list_reached();

    for state in &self.state_machine.states {
      let name: &str = &state.name;
      let warning: String = if !reached.contains(name) {
        format!("has a state '{name}' that nothing leads to")
      } else if !state.is_final && self.state_machine.list_transitions(state).next().is_none() {
        format!("never leaves its state '{name}': write 'final = true' in it if it ends there")
      } else {
        continue;
      };

      loader.push_warning::<StateMachineDefinition>(&self.state_machine.name, warning);
    }

    for transition in &self.state_machine.transitions {
      if self.is_never_first(transition) {
        loader.push_warning::<StateMachineDefinition>(
          &self.state_machine.name,
          format!(
            "never takes '{}', as another needs no 'if' and is always taken first",
            transition.get_path()
          ),
        );
      }
    }
  }

  /// Returns whether another transition out of the state of `transition`, a shared one or its own, is always taken
  /// before it: one listed first that needs no more, or one that takes less time. One out of every state is not asked
  /// about, as each leaves other states.
  fn is_never_first(&self, transition: &DeclaredTransition) -> bool {
    let Some(from) = &transition.from else {
      return false;
    };
    let takes_first = |other: &DeclaredTransition| other.condition.is_none() && other.leaves(from);
    let transitions: &[DeclaredTransition] = &self.state_machine.transitions;

    transitions
      .iter()
      .take_while(|other| !std::ptr::eq(*other, transition))
      .filter(|other| takes_first(other))
      .any(|other| other.trigger == TransitionTrigger::Condition || other.trigger == transition.trigger)
      || transitions.iter().filter(|other| takes_first(other)).any(|other| {
        match (&other.trigger, &transition.trigger) {
          (TransitionTrigger::After(other), TransitionTrigger::After(time)) => other.is_shorter_than(time),
          _ => false,
        }
      })
  }

  /// Returns the names of the states that the state machine can be in after it starts or an action enters one.
  fn list_reached(&self) -> BTreeSet<&'m str> {
    let mut reached: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = self.entered.clone();

    open.push(&self.state_machine.initial);

    while let Some(name) = open.pop() {
      if let Some(state) = self.state_machine.find_state(name)
        && reached.insert(name)
      {
        open.extend(
          self
            .state_machine
            .list_transitions(state)
            .filter(|transition| !self.is_never_first(transition))
            .map(|transition| transition.to.as_str()),
        );
      }
    }

    reached
  }
}
