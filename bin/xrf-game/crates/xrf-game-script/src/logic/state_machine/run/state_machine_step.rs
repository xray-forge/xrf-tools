use xrf_game_expression::ConditionReport;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::event::declaration::declared_event::DeclaredEvent;
use crate::logic::logic_event::LogicEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_id::StateMachineId;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;
use crate::logic::trace::failed_condition::FailedCondition;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::trace::logic_source::LogicSource;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::logic_timers::LogicTimers;
use crate::logic::wake::logic_wake::LogicWake;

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
  id: TransitionInstanceId,
  wake: LogicWake,
}

impl StateMachineStep<'_> {
  /// Starts the state machines that start with the game, and queues in `timers` the times of those that run. Once after
  /// a start or a load.
  pub(crate) fn start_all(&self, api: &mut GameObjectApi<'_>, timers: &mut LogicTimers, tick: &LogicTick) {
    api.context.state_machines.start_all(self.definitions);

    for row in api.context.state_machines.iter() {
      self.queue(api, timers, row.id, tick);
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
    let mut add = |ids: &mut dyn Iterator<Item = TransitionInstanceId>, wake: &LogicWake| {
      transitions.extend(ids.map(|id| WokenTransition { id, wake: wake.clone() }));
    };

    for state_machine in &tick.state_machines {
      add(
        &mut self
          .list_current(api, *state_machine, |trigger| *trigger == TransitionTrigger::Condition)
          .into_iter(),
        &LogicWake::new(LogicCause::Entered),
      );
    }

    for state_machine in &tick.redefined {
      // A time that has not passed yet is in the timers, and the transition is not taken before it.
      add(
        &mut self
          .list_current(api, *state_machine, |trigger| {
            matches!(trigger, TransitionTrigger::Condition | TransitionTrigger::After(_))
          })
          .into_iter(),
        &LogicWake::new(LogicCause::Redefined),
      );
    }

    for due in &tick.due {
      let LogicId::Transition(id) = due else {
        continue;
      };
      let Some((state_machine, transition)) = self.definitions.find_transition(id.transition) else {
        continue;
      };
      let cause: LogicCause = match transition.trigger {
        TransitionTrigger::After(_) => LogicCause::After,
        _ => LogicCause::Interval,
      };

      add(&mut [*id].into_iter(), &LogicWake::new(cause));

      if let Some(row) = api.context.state_machines.get(id.get_instance(state_machine)) {
        let from: u64 = tick.number.saturating_add(1);

        timers.set(*due, Self::find_deadline(&transition.trigger, row.entered, tick, from));
      }
    }

    for change in &tick.changes {
      let wake: LogicWake = LogicWake::new(LogicCause::Changed(change.clone()));

      for transition in self.definitions.list_by_read(&change.read) {
        add(&mut self.list_instances(api, *transition), &wake);
      }
    }

    for (told, wake) in LogicWake::list(&tick.events) {
      for transition in self.definitions.list_by_event(told.event) {
        add(&mut self.list_concerned(api, *transition, told), &wake);
      }
    }

    // Numbers follow the names of the state machines and then the order their transitions are evaluated in.
    transitions.sort_by_key(|woken| woken.id);
    transitions.dedup_by(|next, kept| next.id == kept.id && next.wake.event.is_none());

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
    for StateMachineRequest { id, state } in wakes.requests {
      let from: Option<String> = api.context.state_machines.get(id).map(|row| row.state.clone());
      let actions: Vec<LogicActionOutcome> = self.enter(api, id, &state);

      trace.push(LogicFiring {
        tick: tick.number,
        source: LogicSource::StateMachine { id, from, to: state },
        cause: LogicCause::Request,
        roles: id.to_roles(),
        terms: Vec::new(),
        actions,
      });
    }

    for woken in wakes.transitions {
      trace.wake(LogicId::Transition(woken.id));
      self.evaluate(api, tick, woken, trace);
    }
  }

  /// Takes the transition of `woken` when its state machine is in the state it leaves and its condition holds now.
  fn evaluate(&self, api: &mut GameObjectApi<'_>, tick: &LogicTick, woken: WokenTransition, trace: &mut LogicTrace) {
    let WokenTransition { id, mut wake } = woken;
    let Some((state_machine, transition)) = self.definitions.find_transition(id.transition) else {
      return;
    };
    let instance: StateMachineInstanceId = id.get_instance(state_machine);
    let Some((row, state)) = api.context.state_machines.find_declared(self.definitions, instance) else {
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

    if let Some(subject) = id.subject {
      wake.roles = wake.roles.with_subject(subject);
    }

    let from: Option<String> = Some(state.name.clone());
    let ConditionReport { holds, terms } = api.evaluate(transition.condition.as_ref(), &wake, LogicId::Transition(id));

    if !holds {
      trace.fail(
        LogicId::Transition(id),
        FailedCondition {
          tick: tick.number,
          cause: wake.cause,
          roles: wake.roles,
          terms,
        },
      );

      return;
    }

    let mut actions: Vec<LogicActionOutcome> = api.run_actions(&transition.actions, &wake.roles);

    actions.extend(self.enter(api, instance, &transition.to));

    trace.fire(
      LogicId::Transition(id),
      LogicFiring {
        tick: tick.number,
        source: LogicSource::StateMachine {
          id: instance,
          from,
          to: transition.to.clone(),
        },
        cause: wake.cause,
        roles: wake.roles,
        terms,
        actions,
      },
    );
  }

  /// Puts `id` in `state` and runs the actions of entering it.
  fn enter(&self, api: &mut GameObjectApi<'_>, id: StateMachineInstanceId, state: &str) -> Vec<LogicActionOutcome> {
    let tick: u64 = api.get_tick();

    api.context.state_machines.enter(id, state, tick);

    match self
      .definitions
      .get(id.state_machine)
      .and_then(|state_machine| state_machine.find_state(state))
    {
      Some(state) => api.run_actions(&state.enter, &id.to_roles()),
      None => Vec::new(),
    }
  }

  /// Returns the transitions out of the state of `id` whose trigger `is_woken` accepts.
  fn list_current(
    &self,
    api: &GameObjectApi<'_>,
    id: StateMachineInstanceId,
    is_woken: impl Fn(&TransitionTrigger) -> bool,
  ) -> Vec<TransitionInstanceId> {
    let Some((_, state)) = api.context.state_machines.find_declared(self.definitions, id) else {
      return Vec::new();
    };

    self
      .definitions
      .list_transitions(id.state_machine, state)
      .filter(|(_, transition)| is_woken(&transition.trigger))
      .map(|(transition, _)| TransitionInstanceId {
        transition,
        subject: id.subject,
      })
      .collect()
  }

  /// Returns `transition` for each subject that its state machine has started for, or for its only one.
  fn list_instances(
    &self,
    api: &GameObjectApi<'_>,
    transition: TransitionId,
  ) -> impl Iterator<Item = TransitionInstanceId> {
    self
      .definitions
      .find_transition(transition)
      .into_iter()
      .flat_map(|(state_machine, _)| api.context.state_machines.list_instances(state_machine))
      .map(move |row| TransitionInstanceId {
        transition,
        subject: row.id.subject,
      })
  }

  /// Returns `transition` for each instance of its state machine that `event` concerns. One about somebody concerns, of
  /// a state machine that runs for a subject, the instance of that subject alone.
  fn list_concerned(
    &self,
    api: &GameObjectApi<'_>,
    transition: TransitionId,
    event: &LogicEvent,
  ) -> impl Iterator<Item = TransitionInstanceId> {
    let context: &ScriptContext<'_> = &api.context;
    let is_about_somebody: bool = context
      .event_definitions
      .get(event.event)
      .is_some_and(DeclaredEvent::has_subject);
    // The state machine that runs for a subject, when the event is about one.
    let for_one: Option<StateMachineId> = self
      .definitions
      .find_transition(transition)
      .map(|(state_machine, _)| state_machine)
      .filter(|state_machine| {
        is_about_somebody && self.definitions.get(*state_machine).is_some_and(|it| it.has_subject)
      });
    let concerned: Option<TransitionInstanceId> = for_one.and_then(|state_machine| {
      let id: TransitionInstanceId = TransitionInstanceId {
        transition,
        subject: Some(event.roles.get_subject()?),
      };

      context.state_machines.get(id.get_instance(state_machine)).map(|_| id)
    });
    let all = for_one.is_none().then(|| self.list_instances(api, transition));

    concerned.into_iter().chain(all.into_iter().flatten())
  }

  /// Queues in `timers` the times that `id` waits for in its state, and none of its others.
  fn queue(&self, api: &GameObjectApi<'_>, timers: &mut LogicTimers, id: StateMachineInstanceId, tick: &LogicTick) {
    let current = api.context.state_machines.find_declared(self.definitions, id);

    for (transition_id, transition) in self.definitions.iter_transitions(id.state_machine) {
      let deadline: Option<u64> = current
        .filter(|(_, state)| !state.is_final && transition.leaves(&state.name))
        .and_then(|(row, _)| Self::find_deadline(&transition.trigger, row.entered, tick, tick.number));

      timers.set(
        LogicId::Transition(TransitionInstanceId {
          transition: transition_id,
          subject: id.subject,
        }),
        deadline,
      );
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
