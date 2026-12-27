use xrf_game_expression::{ConditionReport, ExpressionRoles};
use xrf_random::RandomAddress;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_event::LogicEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::state_machine::run::state_machine_timers::StateMachineTimers;
use crate::logic::trace::failed_condition::FailedCondition;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::trace::logic_source::LogicSource;
use crate::logic::trace::logic_trace::LogicTrace;

/// Step of the state machines, which evaluates the transitions the tick woke. Nothing else of a state machine is looked
/// at.
///
/// A state machine takes at most one transition a tick, the first of those woken whose condition holds, so state
/// machines that move each other never loop within one.
pub(crate) struct StateMachineStep<'s> {
  pub(crate) definitions: &'s StateMachineDefinitions,
  pub(crate) timers: &'s mut StateMachineTimers,
}

/// What the tick brought the state machines, fixed before anything runs.
pub(crate) struct StateMachineWakes {
  /// States to enter, asked for by actions or commands.
  requests: Vec<StateMachineRequest>,
  transitions: Vec<WokenTransition>,
}

/// Transition woken by the tick, before its condition is evaluated. Its state machine may be in another state.
struct WokenTransition {
  number: TransitionId,
  cause: LogicCause,
  roles: ExpressionRoles,
}

impl StateMachineStep<'_> {
  /// Random domain of the draws of transitions' conditions.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("logic.state_machines");

  /// Returns what `tick` wakes of the state machines of `api`, in the order it runs.
  pub(crate) fn wake(&mut self, api: &mut GameObjectApi<'_>, tick: &LogicTick) -> StateMachineWakes {
    if !self.timers.is_built {
      self.build(api, tick);
    }

    let mut transitions: Vec<WokenTransition> = Vec::new();
    let mut add = |numbers: &[TransitionId], cause: &LogicCause, roles: ExpressionRoles| {
      transitions.extend(numbers.iter().map(|number| WokenTransition {
        number: *number,
        cause: cause.clone(),
        roles,
      }));
    };

    for state_machine in &tick.state_machines {
      let entered: Vec<TransitionId> = self.list_current(api, *state_machine, |trigger, _| {
        *trigger == TransitionTrigger::Condition
      });

      add(&entered, &LogicCause::Entered, ExpressionRoles::default());
      self.schedule(api, *state_machine, tick);
    }

    for state_machine in self.timers.take_due(tick.number) {
      let due: Vec<TransitionId> = self.list_current(api, state_machine, |trigger, row| tick.is_due(trigger, row));

      add(&due, &LogicCause::Interval, ExpressionRoles::default());
      self.schedule(api, state_machine, tick);
    }

    for change in &tick.changes {
      add(
        self.definitions.list_by_read(&change.read),
        &LogicCause::Changed(change.clone()),
        ExpressionRoles::default(),
      );
    }

    for LogicEvent { kind, roles } in &tick.events {
      add(self.definitions.list_by_event(*kind), &LogicCause::Event(*kind), *roles);
    }

    // Numbers follow the names of the state machines and then the order their transitions are evaluated in.
    transitions.sort_by_key(|woken| woken.number);
    transitions.dedup_by(|next, kept| next.number == kept.number && next.roles.subject.is_none());

    StateMachineWakes {
      requests: api.context.state_machines.take_requests(),
      transitions,
    }
  }

  /// Enters the states asked for, then takes the transitions of `wakes` that hold, and tells `trace` what became of
  /// each.
  pub(crate) fn run(
    &self,
    api: &mut GameObjectApi<'_>,
    tick: &LogicTick,
    wakes: StateMachineWakes,
    trace: &mut LogicTrace,
  ) {
    for StateMachineRequest { state_machine, state } in wakes.requests {
      let from: Option<String> = api
        .context
        .state_machines
        .get(state_machine)
        .map(|row| row.state.clone());
      let actions: Vec<LogicActionOutcome> = self.enter(api, state_machine, &state);

      trace.push(LogicFiring {
        tick: tick.number,
        source: LogicSource::StateMachine {
          state_machine,
          from,
          to: state,
        },
        cause: LogicCause::Request,
        roles: ExpressionRoles::default(),
        terms: Vec::new(),
        actions,
      });
    }

    for woken in wakes.transitions {
      trace.wake(LogicId::Transition(woken.number));
      self.evaluate(api, tick, woken, trace);
    }
  }

  /// Takes the transition of `woken` when its state machine is in the state it leaves and its condition holds now.
  fn evaluate(&self, api: &mut GameObjectApi<'_>, tick: &LogicTick, woken: WokenTransition, trace: &mut LogicTrace) {
    let WokenTransition { number, cause, roles } = woken;
    let Some((state_machine, transition)) = self.definitions.find_transition(number) else {
      return;
    };
    let Some((row, state)) = api
      .context
      .state_machines
      .find_declared(self.definitions, state_machine)
    else {
      return;
    };

    // A state machine that moved this tick was woken in a state it has left.
    if row.entered == tick.number || state.is_final || !transition.leaves(&state.name) {
      return;
    }

    if let TransitionTrigger::After(time) = &transition.trigger
      && tick.number.saturating_sub(row.entered) < tick.count_ticks(*time)
    {
      return;
    }

    let from: Option<String> = Some(state.name.clone());
    let cause: LogicCause = match (cause, &transition.trigger) {
      (LogicCause::Interval, TransitionTrigger::After(_)) => LogicCause::After,
      (cause, _) => cause,
    };
    let ConditionReport { holds, terms } = api.evaluate(
      transition.condition.as_ref(),
      &roles,
      Self::RANDOM_DOMAIN,
      u64::from(number.0),
    );

    if !holds {
      trace.fail(
        LogicId::Transition(number),
        FailedCondition {
          tick: tick.number,
          cause,
          roles,
          terms,
        },
      );

      return;
    }

    let mut actions: Vec<LogicActionOutcome> = api.run_actions(&transition.actions, &roles);

    actions.extend(self.enter(api, state_machine, &transition.to));

    trace.fire(
      LogicId::Transition(number),
      LogicFiring {
        tick: tick.number,
        source: LogicSource::StateMachine {
          state_machine,
          from,
          to: transition.to.clone(),
        },
        cause,
        roles,
        terms,
        actions,
      },
    );
  }

  /// Puts `state_machine` in `state` and runs the actions of entering it.
  fn enter(&self, api: &mut GameObjectApi<'_>, state_machine: StateMachineId, state: &str) -> Vec<LogicActionOutcome> {
    let tick: u64 = api.get_tick();

    api.context.state_machines.enter(state_machine, state, tick);

    match self
      .definitions
      .get(state_machine)
      .and_then(|state_machine| state_machine.find_state(state))
    {
      Some(state) => api.run_actions(&state.enter, &ExpressionRoles::default()),
      None => Vec::new(),
    }
  }

  /// Starts the state machines that start with the game, and adds the timers of those that run. Once after a start or a
  /// load.
  fn build(&mut self, api: &mut GameObjectApi<'_>, tick: &LogicTick) {
    api.context.state_machines.start_all(self.definitions);

    let running: Vec<StateMachineId> = api.context.state_machines.iter().map(|row| row.state_machine).collect();

    for state_machine in running {
      // Looked at from the last tick on, as a time may end at this one.
      if let Some(next) = self.find_next(api, state_machine, tick, tick.number.saturating_sub(1)) {
        self.timers.add(state_machine, next);
      }
    }

    self.timers.is_built = true;
  }

  /// Adds the timer of the next time that `state_machine` waits for in its state, if any.
  fn schedule(&mut self, api: &GameObjectApi<'_>, state_machine: StateMachineId, tick: &LogicTick) {
    if let Some(next) = self.find_next(api, state_machine, tick, tick.number) {
      self.timers.add(state_machine, next);
    }
  }

  /// Returns the first tick after `after` at which a time that `state_machine` waits for in its state ends.
  fn find_next(
    &self,
    api: &GameObjectApi<'_>,
    state_machine: StateMachineId,
    tick: &LogicTick,
    after: u64,
  ) -> Option<u64> {
    let (row, state) = api
      .context
      .state_machines
      .find_declared(self.definitions, state_machine)?;

    self
      .definitions
      .list_transitions(state_machine, state)
      .filter_map(|(_, transition)| tick.find_next(&transition.trigger, row, after))
      .min()
  }

  /// Returns the transitions out of the state of `state_machine` whose trigger `is_woken` accepts.
  fn list_current(
    &self,
    api: &GameObjectApi<'_>,
    state_machine: StateMachineId,
    is_woken: impl Fn(&TransitionTrigger, &StateMachineInstance) -> bool,
  ) -> Vec<TransitionId> {
    let Some((row, state)) = api
      .context
      .state_machines
      .find_declared(self.definitions, state_machine)
    else {
      return Vec::new();
    };

    self
      .definitions
      .list_transitions(state_machine, state)
      .filter(|(_, transition)| is_woken(&transition.trigger, row))
      .map(|(number, _)| number)
      .collect()
  }
}
