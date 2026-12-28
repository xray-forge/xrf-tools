use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::Condition;
use xrf_text::EditDistance;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::condition::logic_roles::LogicRoles;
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
  /// be evaluated, states that pass to each other for ever, and entities nobody plays. Returns whether nothing is.
  pub(crate) fn check(&self, loader: &mut DefinitionLoader) -> bool {
    let name: &str = &self.state_machine.name;
    let roles: LogicRoles<'_> = LogicRoles {
      events: self.events,
      has_subject: self.state_machine.has_subject,
    };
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
      let enter_problem: Option<String> = if state
        .enter
        .iter()
        .flat_map(GameActionCall::list_roles)
        .any(|role| !roles.is_own_subject(role))
      {
        Some(String::from(
          "names an entity of an event, and any transition may lead here: write it in a transition's 'do'",
        ))
      } else {
        roles.find_problem(None, &state.enter, None)
      };

      if let Some(problem) = enter_problem {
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

      if let Some(problem) = roles.find_problem(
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
          "goes round for ever, a state each tick, as nothing waits in '{}': write a 'when' in one of the transitions",
          round.join("', '")
        ),
      ));
    }

    for (path, problem) in &failures {
      loader.push_failure::<StateMachineDefinition>(name, path, problem);
    }

    if failures.is_empty() {
      self.warn(loader);
    }

    failures.is_empty()
  }

  /// Warns of each state that nothing leads to, each that nothing leaves and that is not final, and each transition
  /// that another is always taken before.
  fn warn(&self, loader: &mut DefinitionLoader) {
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
          (TransitionTrigger::After(other), TransitionTrigger::After(time)) => other < time,
          _ => false,
        }
      })
  }

  /// Returns the names of the states that the state machine can be in after it starts.
  fn list_reached(&self) -> BTreeSet<&'m str> {
    let mut reached: BTreeSet<&str> = BTreeSet::new();
    let mut open: Vec<&str> = vec![&self.state_machine.initial];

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
      "write 'when.changed', 'when.event' or 'when.every', or add the same transition without an 'if' after it";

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
