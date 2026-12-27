use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::Condition;
use xrf_text::EditDistance;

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
}

impl<'m> StateMachineChecks<'m> {
  pub(crate) fn new(state_machine: &'m DeclaredStateMachine) -> Self {
    Self { state_machine }
  }

  /// Reports what is wrong with the state machine to `loader`: states that are not there, transitions that would never
  /// be evaluated, states that pass to each other for ever, and entities nobody plays. Returns whether nothing is.
  pub(crate) fn check(&self, loader: &mut DefinitionLoader) -> bool {
    let name: &str = &self.state_machine.name;
    let mut failures: Vec<(String, String)> = Vec::new();

    if let Some(problem) = self.find_state_problem(&self.state_machine.initial) {
      failures.push((String::from("initial"), problem));
    }

    for state in &self.state_machine.states {
      if state.enter.iter().any(|action| action.get_role().is_some()) {
        failures.push((
          format!("states.{}.enter", state.name),
          String::from(
            "names an entity of an event, and any transition may lead here: write it in a transition's 'do'",
          ),
        ));
      }

      if state.is_final && self.list_own(state).next().is_some() {
        failures.push((
          format!("states.{}.transitions", state.name),
          String::from("leaves a final state, which nothing does"),
        ));
      }
    }

    for (path, transition) in self.list_paths() {
      if let Some(problem) = self.find_state_problem(&transition.to) {
        failures.push((format!("{path}.to"), problem));
      }

      if let Some(problem) = LogicRoles::find_problem(
        transition.condition.as_ref(),
        &transition.actions,
        transition.trigger.get_roles(),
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
  /// that one before it always comes before.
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

    for (path, transition) in self.list_paths() {
      if self.is_never_first(transition) {
        loader.push_warning::<StateMachineDefinition>(
          &self.state_machine.name,
          format!("never takes '{path}', as one before it needs no 'if' and is taken first"),
        );
      }
    }
  }

  /// Returns the states that pass to each other without waiting for anything, if any do. Each would be left as soon as
  /// it is entered.
  fn find_round(&self) -> Option<Vec<&'m str>> {
    self.state_machine.states.iter().find_map(|state| {
      let mut passed: Vec<&str> = vec![&state.name];

      while let Some(next) = passed.last().and_then(|name| self.find_passed_to(name)) {
        if let Some(start) = passed.iter().position(|name| *name == next) {
          return Some(passed.split_off(start));
        }

        passed.push(next);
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

  /// Returns whether a transition listed before `transition` out of the same state is always taken first. One out of
  /// every state is not asked about, as each leaves other states.
  fn is_never_first(&self, transition: &DeclaredTransition) -> bool {
    transition.from.is_some()
      && self
        .state_machine
        .transitions
        .iter()
        .take_while(|other| !std::ptr::eq(*other, transition))
        .any(|other| {
          other.from == transition.from
            && other.condition.is_none()
            && (other.trigger == TransitionTrigger::Condition || other.trigger == transition.trigger)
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
            .map(|transition| transition.to.as_str()),
        );
      }
    }

    reached
  }

  /// Returns each transition with its path in the definition.
  fn list_paths(&self) -> Vec<(String, &'m DeclaredTransition)> {
    let mut paths: Vec<(String, &DeclaredTransition)> = Vec::new();
    let mut number: usize = 0;
    let mut last: Option<&Option<String>> = None;

    for transition in &self.state_machine.transitions {
      number = if last == Some(&transition.from) { number + 1 } else { 1 };
      last = Some(&transition.from);
      paths.push((
        match &transition.from {
          Some(state) => format!("states.{state}.transitions.{number}"),
          None => format!("transitions.{number}"),
        },
        transition,
      ));
    }

    paths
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
