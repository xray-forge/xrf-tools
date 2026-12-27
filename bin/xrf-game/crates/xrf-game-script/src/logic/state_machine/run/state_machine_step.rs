use xrf_game_expression::{ConditionReport, ExpressionRoles};
use xrf_random::RandomAddress;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_event::LogicEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::trace::failed_condition::FailedCondition;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::trace::logic_source::LogicSource;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::logic_timers::LogicTimers;

/// Step of the state machines, which evaluates the transitions the tick woke. Nothing else of a state machine is looked
/// at.
///
/// A state machine takes at most one transition a tick, the first of those woken whose condition holds, so state
/// machines that move each other never loop within one.
pub(crate) struct StateMachineStep<'s> {
  pub(crate) definitions: &'s StateMachineDefinitions,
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

  /// Starts the state machines that start with the game, and queues in `timers` the times of those that run. Once after
  /// a start or a load.
  pub(crate) fn start_all(&self, api: &mut GameObjectApi<'_>, timers: &mut LogicTimers, tick: &LogicTick) {
    api.context.state_machines.start_all(self.definitions);

    for row in api.context.state_machines.iter() {
      self.queue(api, timers, row.state_machine, tick);
    }
  }

  /// Queues in `timers` the times of each state entered in the last tick, in place of those of the state before it.
  pub(crate) fn queue_entered(&self, api: &GameObjectApi<'_>, timers: &mut LogicTimers, tick: &LogicTick) {
    for state_machine in &tick.state_machines {
      self.queue(api, timers, *state_machine, tick);
    }
  }

  /// Returns what `tick` wakes of the state machines of `api`, in the order it runs, and queues in `timers` the next
  /// time of the transitions that are due.
  pub(crate) fn wake(
    &self,
    api: &mut GameObjectApi<'_>,
    timers: &mut LogicTimers,
    tick: &LogicTick,
  ) -> StateMachineWakes {
    let mut transitions: Vec<WokenTransition> = Vec::new();
    let mut add = |numbers: &[TransitionId], cause: &LogicCause, roles: ExpressionRoles| {
      transitions.extend(numbers.iter().map(|number| WokenTransition {
        number: *number,
        cause: cause.clone(),
        roles,
      }));
    };

    for state_machine in &tick.state_machines {
      let entered: Vec<TransitionId> =
        self.list_current(api, *state_machine, |trigger| *trigger == TransitionTrigger::Condition);

      add(&entered, &LogicCause::Entered, ExpressionRoles::default());
    }

    for state_machine in &tick.redefined {
      // A time that has not passed yet is in the timers, and the transition is not taken before it.
      let redefined: Vec<TransitionId> = self.list_current(api, *state_machine, |trigger| {
        matches!(trigger, TransitionTrigger::Condition | TransitionTrigger::After(_))
      });

      add(&redefined, &LogicCause::Redefined, ExpressionRoles::default());
    }

    for due in &tick.due {
      let LogicId::Transition(number) = due else {
        continue;
      };
      let Some((state_machine, transition)) = self.definitions.find_transition(*number) else {
        continue;
      };
      let cause: LogicCause = match transition.trigger {
        TransitionTrigger::After(_) => LogicCause::After,
        _ => LogicCause::Interval,
      };

      add(&[*number], &cause, ExpressionRoles::default());

      if let Some(row) = api.context.state_machines.get(state_machine) {
        let from: u64 = tick.number.saturating_add(1);

        timers.set(*due, Self::find_deadline(&transition.trigger, row.entered, tick, from));
      }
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
      && tick.number < tick.find_end(*time, row.entered)
    {
      return;
    }

    let from: Option<String> = Some(state.name.clone());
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

  /// Returns the transitions out of the state of `state_machine` whose trigger `is_woken` accepts.
  fn list_current(
    &self,
    api: &GameObjectApi<'_>,
    state_machine: StateMachineId,
    is_woken: impl Fn(&TransitionTrigger) -> bool,
  ) -> Vec<TransitionId> {
    let Some((_, state)) = api
      .context
      .state_machines
      .find_declared(self.definitions, state_machine)
    else {
      return Vec::new();
    };

    self
      .definitions
      .list_transitions(state_machine, state)
      .filter(|(_, transition)| is_woken(&transition.trigger))
      .map(|(number, _)| number)
      .collect()
  }

  /// Queues in `timers` the times that `state_machine` waits for in its state, and none of its others.
  fn queue(&self, api: &GameObjectApi<'_>, timers: &mut LogicTimers, state_machine: StateMachineId, tick: &LogicTick) {
    let current = api
      .context
      .state_machines
      .find_declared(self.definitions, state_machine);

    for (number, transition) in self.definitions.iter_transitions(state_machine) {
      let deadline: Option<u64> = current
        .filter(|(_, state)| !state.is_final && transition.leaves(&state.name))
        .and_then(|(row, _)| Self::find_deadline(&transition.trigger, row.entered, tick, tick.number));

      timers.set(LogicId::Transition(number), deadline);
    }
  }

  /// Returns the first tick, `from` or later, at which a time ends that `trigger` waits for in a state entered at
  /// `entered`. An earlier one was looked at in its tick.
  fn find_deadline(trigger: &TransitionTrigger, entered: u64, tick: &LogicTick, from: u64) -> Option<u64> {
    match trigger {
      TransitionTrigger::After(time) => Some(tick.find_end(*time, entered)).filter(|end| *end >= from),
      TransitionTrigger::Interval(interval) => Some(tick.find_interval_end(*interval, entered, from)),
      TransitionTrigger::Condition | TransitionTrigger::Changed(_) | TransitionTrigger::Event(_) => None,
    }
  }
}
