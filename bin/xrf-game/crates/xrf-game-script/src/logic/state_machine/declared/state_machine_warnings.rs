use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionLoader;

use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;

/// Warnings of what one state machine's graph never does, which count the actions that enter its states from outside.
pub(crate) struct StateMachineWarnings<'m> {
  pub(crate) state_machine: &'m DeclaredStateMachine,
  /// States that actions enter.
  pub(crate) entered: Vec<&'m str>,
}

impl<'m> StateMachineWarnings<'m> {
  /// Warns of each state that nothing leads to, each that nothing leaves and that is not final, and each transition
  /// that another is always taken before. A quest is warned of too when it never starts or never ends.
  pub(crate) fn report(&self, loader: &mut DefinitionLoader) {
    let form: StateMachineForm = self.state_machine.form;
    let reached: BTreeSet<&str> = self.list_reached();

    if let Some(warning) = self.find_quest_warning(&reached) {
      form.push_warning(loader, &self.state_machine.name, warning);

      return;
    }

    for state in &self.state_machine.states {
      let name: &str = &state.name;
      let warning: String = if Self::is_left_out(form, state) {
        continue;
      } else if !reached.contains(name) {
        format!("has a state '{name}' that nothing leads to")
      } else if self.is_never_paid(state) {
        format!("never pays its 'rewards', as each transition to '{name}' has its own")
      } else if !state.is_final
        && self
          .state_machine
          .list_transitions(state)
          .all(|transition| transition.objective.is_some())
      {
        match form {
          StateMachineForm::StateMachine => {
            format!("never leaves its state '{name}': write 'final = true' in it if it ends there")
          }
          StateMachineForm::Quest => {
            format!("never leaves its state '{name}': lead it to 'done', 'failed' or 'cancelled' if it ends there")
          }
        }
      } else {
        continue;
      };

      form.push_warning(loader, &self.state_machine.name, warning);
    }

    for transition in &self.state_machine.transitions {
      if self.is_never_first(transition) {
        form.push_warning(
          loader,
          &self.state_machine.name,
          format!(
            "never takes '{}', as another needs no 'if' and is always taken first",
            transition.get_path(form)
          ),
        );
      }
    }
  }

  /// Returns whether the rewards of `state` are never paid, as each way into it has rewards of its own.
  fn is_never_paid(&self, state: &DeclaredState) -> bool {
    !state.rewards.is_empty()
      && !self.entered.contains(&state.name.as_str())
      && self
        .state_machine
        .transitions
        .iter()
        .filter(|transition| transition.to == state.name)
        .all(|transition| transition.rewards.is_some())
  }

  /// Returns the warning of a quest that nothing starts, or that `reached`, the states it can be in, never ends.
  fn find_quest_warning(&self, reached: &BTreeSet<&str>) -> Option<&'static str> {
    if self.state_machine.form != StateMachineForm::Quest {
      return None;
    }

    if reached.len() == 1 {
      return Some("never starts: write what starts it under 'starts'");
    }

    reached
      .iter()
      .all(|state| QuestEnding::find(state).is_none())
      .then_some("never ends: no transition leads to 'done', 'failed' or 'cancelled'")
  }

  /// Returns whether `state` is an ending that a quest has without writing it or rewards for it, so nothing need lead
  /// to it.
  fn is_left_out(form: StateMachineForm, state: &DeclaredState) -> bool {
    form == StateMachineForm::Quest
      && state.enter.is_empty()
      && state.rewards.is_empty()
      && QuestEnding::find(&state.name).is_some()
  }

  /// Returns whether another transition out of the state of `transition`, a shared one or its own, is always taken
  /// before it: one listed first that needs no more, or one that takes less time. One out of every state is not asked
  /// about, as each leaves other states, nor are the times of a quest with parameters, which may be different each
  /// time.
  fn is_never_first(&self, transition: &DeclaredTransition) -> bool {
    let Some(from) = &transition.from else {
      return false;
    };
    let takes_first =
      |other: &DeclaredTransition| other.condition.is_none() && other.objective.is_none() && other.leaves(from);
    let transitions: &[DeclaredTransition] = &self.state_machine.transitions;
    let is_time =
      |trigger: &TransitionTrigger| matches!(trigger, TransitionTrigger::After(_) | TransitionTrigger::Interval(_));
    let knows_trigger: bool = self.state_machine.template.is_none() || !is_time(&transition.trigger);

    transitions
      .iter()
      .take_while(|other| !std::ptr::eq(*other, transition))
      .filter(|other| takes_first(other))
      .any(|other| {
        other.trigger == TransitionTrigger::Condition || (knows_trigger && other.trigger == transition.trigger)
      })
      || transitions.iter().filter(|other| takes_first(other)).any(|other| {
        match (&other.trigger, &transition.trigger) {
          (TransitionTrigger::After(other), TransitionTrigger::After(time)) if knows_trigger => {
            other.is_shorter_than(time)
          }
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
