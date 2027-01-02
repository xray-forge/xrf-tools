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
use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;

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
    let form: StateMachineForm = self.state_machine.form;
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
          form.get_transitions_path(Some(&state.name)),
          String::from("leaves a final state, which nothing does"),
        ));
      }
    }

    for transition in &self.state_machine.transitions {
      let path: String = transition.get_path(form);

      if let Some(problem) = self.find_target_problem(&transition.to) {
        failures.push((transition.get_target_path(form), problem));
      }

      if let Some(problem) = self.find_field_problem(
        transition.condition.as_ref(),
        &transition.actions,
        transition.trigger.get_event(),
      ) {
        failures.push((path.clone(), problem));
      }

      if let Some(problem) = self.find_reward_problem(transition) {
        failures.push((format!("{path}.rewards"), problem));
      }

      if let Some(problem) = self.find_wait_problem(transition) {
        failures.push((path, problem));
      }
    }

    if let Some(round) = self.find_round() {
      failures.push((
        form.get_transitions_path(Some(round[0])),
        format!(
          "goes round for ever, a state each tick, as nothing waits in '{}': give one of the transitions 'on', 'after' or an 'if'",
          round.join("', '")
        ),
      ));
    }

    for (state, later) in &self.state_machine.former {
      let problem: Option<String> = if self.state_machine.find_state(state).is_some() {
        Some(format!("the {} still has the state '{state}'", form.get_noun()))
      } else {
        self.find_target_problem(later)
      };

      failures.extend(problem.map(|problem| (format!("former.{state}"), problem)));
    }

    let is_sound: bool = failures.is_empty();

    for (path, problem) in failures {
      form.push_failure(loader, name, &path, problem);
    }

    is_sound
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
      return Some(String::from(match self.state_machine.form {
        StateMachineForm::StateMachine => {
          "names 'subject', which only a state machine with 'subject = true' has, or what waits for an event that has one"
        }
        StateMachineForm::Quest => "names 'subject', which only what waits for an event that has one knows",
      }));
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
      .find(|transition| {
        transition.trigger == TransitionTrigger::Condition
          && transition.condition.is_none()
          && transition.objective.is_none()
      })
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
    let remedy: &str = match transition.objective {
      Some(_) => "write 'on', 'changed', 'every' or 'every_game'",
      None => "write 'on', 'changed', 'every' or 'every_game', or add the same transition without an 'if' after it",
    };
    let condition: &Condition = transition.condition.as_ref()?;
    let is_branch: bool = transition.objective.is_none()
      && self.state_machine.transitions.iter().any(|other| {
        other.from == transition.from
          && other.trigger == transition.trigger
          && other.condition.is_none()
          && other.objective.is_none()
      });

    if is_branch || !transition.trigger.hears_changes() {
      return None;
    }

    let reads: ConditionReads = ConditionReads::of(condition);

    if let Some(untracked) = reads.describe_untracked() {
      return Some(format!(
        "may miss what it waits for, as nothing tells when {untracked} changes: {remedy}"
      ));
    }

    reads
      .tracked
      .is_empty()
      .then(|| format!("is evaluated only once, as its 'if' reads nothing that changes: {remedy}"))
  }

  /// Returns the reason `transition` may not have the rewards it has: only the end of a quest pays.
  fn find_reward_problem(&self, transition: &DeclaredTransition) -> Option<String> {
    transition.rewards.as_ref()?;

    match self.state_machine.form {
      StateMachineForm::StateMachine => Some(String::from("are of a quest alone: give them by 'do'")),
      StateMachineForm::Quest => QuestEnding::find(&transition.to).is_none().then(|| {
        format!(
          "are paid as the quest ends, and '{}' is no ending: give them by 'do'",
          transition.to
        )
      }),
    }
  }

  /// Returns the reason the state machine has no state `name`, if it has none.
  fn find_state_problem(&self, name: &str) -> Option<String> {
    self.state_machine.find_state(name).is_none().then(|| {
      let names = self.state_machine.states.iter().map(|state| state.name.as_str());
      let noun: &str = self.state_machine.form.get_noun();

      match EditDistance::find_closest(name, names) {
        Some(closest) => format!("the {noun} has no state '{name}'; did you mean '{closest}'?"),
        None => format!("the {noun} has no state '{name}'"),
      }
    })
  }

  /// Returns the reason that nothing may lead to the state `name`: there is none, or it is where a quest waits to
  /// start.
  fn find_target_problem(&self, name: &str) -> Option<String> {
    if self.state_machine.form == StateMachineForm::Quest && name == self.state_machine.initial {
      return Some(format!("leads back to '{name}', and a quest starts once"));
    }

    self.find_state_problem(name)
  }
}
