use xrf_collections::BTreeSet;
use xrf_game_definition::{DefinitionLoader, DefinitionReference};
use xrf_game_expression::Condition;
use xrf_text::EditDistance;

use crate::event::declaration::declared_event::DeclaredEvent;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_kind::EventKind;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::condition::logic_fields::LogicFields;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;

/// Checks of one state machine's own graph, which its definition alone decides.
pub(crate) struct StateMachineChecks<'m> {
  state_machine: &'m DeclaredStateMachine,
  events: &'m EventDefinitions,
}

impl<'m> StateMachineChecks<'m> {
  pub(crate) fn new(state_machine: &'m DeclaredStateMachine, events: &'m EventDefinitions) -> Self {
    Self { state_machine, events }
  }

  /// Reports what is wrong with the state machine to `loader`: states that are not there, transitions that would never
  /// be evaluated, states that pass to each other for ever, and a subject that is not there. Returns whether nothing
  /// is.
  pub(crate) fn check(&self, loader: &mut DefinitionLoader) -> bool {
    let name: &str = &self.state_machine.name;
    let mut failures: Vec<(String, String)> = Vec::new();

    if let Some(problem) = self.find_state_problem(&self.state_machine.initial) {
      failures.push((String::from("initial"), problem));
    }

    if self.state_machine.is_autostart && self.state_machine.has_subject {
      failures.push((
        String::from("autostart"),
        String::from("names no subject to start for: start it by the action 'start_state_machine' with an 'entity'"),
      ));
    }

    for state in &self.state_machine.states {
      if let Some(problem) = self.find_field_problem(None, &state.enter, None) {
        failures.push((format!("states.{}.enter", state.name), problem));
      }

      if state.is_final && self.list_own(state).next().is_some() {
        failures.push((
          format!("states.{}.transitions", state.name),
          String::from("leaves a final state, which nothing does"),
        ));
      }
    }

    for transition in &self.state_machine.transitions {
      let path: String = transition.get_path();

      if let Some(problem) = self.find_state_problem(&transition.to) {
        failures.push((format!("{path}.to"), problem));
      }

      if let Some(problem) = self.find_field_problem(
        transition.condition.as_ref(),
        &transition.actions,
        transition.trigger.get_event(),
      ) {
        failures.push((path.clone(), problem));
      }

      if let Some(problem) = self.find_wait_problem(transition) {
        failures.push((path, problem));
      }
    }

    if let Some(round) = self.find_round() {
      failures.push((
        format!("states.{}.transitions", round[0]),
        format!(
          "goes round for ever, a state each tick, as nothing waits in '{}': give one of the transitions 'on', 'after' or an 'if'",
          round.join("', '")
        ),
      ));
    }

    for (path, problem) in &failures {
      loader.push_failure::<StateMachineDefinition>(name, path, problem);
    }

    failures.is_empty()
  }

  /// Returns the reason `condition` or `actions` ask for a subject that neither the state machine nor `waited`, the
  /// event they run at, has, or that an action emits what it cannot, if they do.
  fn find_field_problem(
    &self,
    condition: Option<&Condition>,
    actions: &[GameActionCall],
    waited: Option<&DefinitionReference<EventKind>>,
  ) -> Option<String> {
    let has_subject: bool = self.state_machine.has_subject
      || waited
        .and_then(|waited| self.events.get(self.events.find(waited.get_name())?))
        .is_some_and(DeclaredEvent::has_subject);

    if !has_subject && LogicFields::new(condition, actions).has_subject() {
      return Some(String::from(
        "names 'subject', which only a state machine with 'subject = true' has, or what waits for an event that has one",
      ));
    }

    LogicFields::find_event_problem(actions, self.events)
  }

  /// Returns the states that pass to each other without waiting for anything, if any do. Each would be left as soon as
  /// it is entered.
  fn find_round(&self) -> Option<Vec<&'m str>> {
    // Each state passes to one at most, so none need be walked from twice.
    let mut walked: BTreeSet<&str> = BTreeSet::new();

    self.state_machine.states.iter().find_map(|state| {
      let mut passed: Vec<&str> = Vec::new();
      let mut next: Option<&str> = Some(&state.name);

      while let Some(name) = next {
        if !walked.insert(name) {
          let start: usize = passed.iter().position(|passed| *passed == name)?;

          return Some(passed.split_off(start));
        }

        passed.push(name);
        next = self.find_passed_to(name);
      }

      None
    })
  }

  /// Returns the state that the state `name` leads to at once, whatever holds.
  fn find_passed_to(&self, name: &str) -> Option<&'m str> {
    self
      .state_machine
      .list_transitions(self.state_machine.find_state(name)?)
      .find(|transition| transition.trigger == TransitionTrigger::Condition && transition.condition.is_none())
      .map(|transition| transition.to.as_str())
  }

  fn list_own(&self, state: &DeclaredState) -> impl Iterator<Item = &'m DeclaredTransition> {
    self
      .state_machine
      .transitions
      .iter()
      .filter(move |transition| transition.from.as_ref() == Some(&state.name))
  }

  /// Returns the reason `transition` would not be evaluated again as what its condition reads changes, if it would not.
  /// One followed by the same transition without a condition is evaluated once by design.
  fn find_wait_problem(&self, transition: &DeclaredTransition) -> Option<String> {
    const REMEDY: &str =
      "write 'on', 'changed', 'every' or 'every_game', or add the same transition without an 'if' after it";

    let condition: &Condition = transition.condition.as_ref()?;
    let is_branch: bool = self
      .state_machine
      .transitions
      .iter()
      .any(|other| other.from == transition.from && other.trigger == transition.trigger && other.condition.is_none());

    if is_branch || !transition.trigger.hears_changes() {
      return None;
    }

    let reads: ConditionReads = ConditionReads::of(condition);

    if let Some(untracked) = reads.describe_untracked() {
      return Some(format!(
        "may miss what it waits for, as nothing tells when {untracked} changes: {REMEDY}"
      ));
    }

    reads
      .tracked
      .is_empty()
      .then(|| format!("is evaluated only once, as its 'if' reads nothing that changes: {REMEDY}"))
  }

  /// Returns the reason the state machine has no state `name`, if it has none.
  fn find_state_problem(&self, name: &str) -> Option<String> {
    self.state_machine.find_state(name).is_none().then(|| {
      let names = self.state_machine.states.iter().map(|state| state.name.as_str());

      match EditDistance::find_closest(name, names) {
        Some(closest) => format!("the state machine has no state '{name}'; did you mean '{closest}'?"),
        None => format!("the state machine has no state '{name}'"),
      }
    })
  }
}
