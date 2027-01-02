use xrf_game_expression::ConditionReport;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::event::declaration::declared_event::DeclaredEvent;
use crate::logic::logic_event::LogicEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::quest::quest_reward::QuestReward;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::state_machine_request::StateMachineRequest;
use crate::logic::state_machine::run::state_machine_wakes::StateMachineWakes;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;
use crate::logic::state_machine::run::woken_transition::WokenTransition;
use crate::logic::trace::failed_condition::FailedCondition;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::trace::logic_source::LogicSource;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::logic_deadline::LogicDeadline;
use crate::logic::wake::logic_moment::LogicMoment;
use crate::logic::wake::logic_timers::LogicTimers;
use crate::logic::wake::logic_wake::LogicWake;
use crate::logic::wake::world_change::WorldChange;
use crate::logic::wake::world_read::WorldRead;

/// Step of the state machines, which evaluates the transitions the tick woke. Nothing else of a state machine is looked
/// at.
///
/// A state machine first takes a transition that a condition or time woke, then hears the tick's events one at a time,
/// each in the state that the one before left it in. For each it takes the first transition whose condition holds, so
/// events of one tick lead where they would on ticks of their own, and state machines that move each other never loop
/// within one.
pub(crate) struct StateMachineStep<'s> {
  pub(crate) definitions: &'s StateMachineDefinitions,
}

impl StateMachineStep<'_> {
  /// Starts the state machines that start with the game, and queues in `timers` the times of those that run. Once after
  /// a start or a load.
  pub(crate) fn start_all(&self, api: &mut GameObjectApi<'_>, timers: &mut LogicTimers, tick: &LogicTick) {
    api.context.logic.state_machines.start_all(self.definitions);

    for row in api.context.logic.state_machines.iter() {
      self.queue(api, timers, row.id, tick);
    }
  }

  /// Queues in `timers` the times of each state entered in the last tick, in place of those of the state before it.
  pub(crate) fn queue_entered(&self, api: &GameObjectApi<'_>, timers: &mut LogicTimers, tick: &LogicTick) {
    for state_machine in &tick.state_machines {
      self.queue(api, timers, *state_machine, tick);
    }
  }

  /// Returns what `tick` wakes of the state machines of `api` beside its events, and queues in `timers` the next time
  /// of the transitions that are due.
  pub(crate) fn wake(
    &self,
    api: &mut GameObjectApi<'_>,
    timers: &mut LogicTimers,
    tick: &LogicTick,
  ) -> StateMachineWakes {
    let mut transitions: Vec<WokenTransition> = Vec::new();
    let mut add = |ids: &mut dyn Iterator<Item = TransitionInstanceId>, wake: &LogicWake| {
      transitions.extend(ids.filter_map(|id| WokenTransition::new(self.definitions, id, wake.clone())));
    };

    for state_machine in &tick.state_machines {
      add(
        &mut self
          .list_current(api, *state_machine, DeclaredTransition::is_judged_on_entry)
          .into_iter(),
        &LogicWake::new(LogicCause::Entered),
      );
    }

    for state_machine in &tick.redefined {
      // A time that has not passed yet is in the timers, and the transition is not taken before it.
      add(
        &mut self
          .list_current(api, *state_machine, |transition| {
            transition.is_judged_on_entry()
              || matches!(
                transition.trigger,
                TransitionTrigger::After(_) | TransitionTrigger::Objectives
              )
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

      if let Some(row) = api.context.logic.state_machines.get(id.get_instance(state_machine)) {
        let deadline: Option<LogicDeadline> = if row.has_done(transition) {
          None
        } else {
          Self::find_deadline(&transition.trigger, row.get_entered(), tick, tick.time.now)
        };

        timers.set(*due, deadline);
      }
    }

    for changes in tick.changes.chunk_by(|change, next| change.read == next.read) {
      for (id, change) in self.list_changed(api, changes) {
        add(
          &mut [id].into_iter(),
          &LogicWake::new(LogicCause::Changed(change.clone())),
        );
      }
    }

    StateMachineWakes {
      requests: api.context.logic.state_machines.take_requests(),
      transitions,
    }
  }

  /// Enters the states asked for, then takes the transitions of `wakes` and of the events of `tick` that hold, and
  /// tells `trace` what became of each.
  pub(crate) fn run(
    &self,
    api: &mut GameObjectApi<'_>,
    tick: &LogicTick,
    wakes: StateMachineWakes,
    trace: &mut LogicTrace,
  ) {
    for StateMachineRequest { id, state } in wakes.requests {
      // A quest may have ended after the state was asked for.
      if api
        .context
        .logic
        .state_machines
        .is_kept_ended(self.definitions, id, &state)
      {
        log::debug!(
          "Quest '{}' ended in the tick it was asked to enter '{state}', and stays so",
          self.definitions.get(id.state_machine).map_or("", |quest| &quest.name)
        );

        continue;
      }

      let from: Option<String> = api.context.logic.state_machines.get(id).map(|row| row.state.clone());
      let rewards: &[QuestReward] = self
        .definitions
        .get(id.state_machine)
        .and_then(|state_machine| state_machine.find_state(&state))
        .map_or(&[], |state| &state.rewards);
      let mut actions: Vec<LogicActionOutcome> = QuestReward::pay_all(rewards, api);

      actions.extend(self.enter(api, tick, id, &state));

      trace.push(LogicFiring {
        tick: tick.time.now.tick,
        source: LogicSource::StateMachine { id, from, to: state },
        cause: LogicCause::Request,
        fields: id.to_fields(),
        terms: Vec::new(),
        actions,
      });
    }

    let mut transitions: Vec<WokenTransition> = wakes.transitions;

    for (told, wake) in LogicWake::list(&tick.events) {
      for transition in self.definitions.list_by_event(told.event) {
        transitions.extend(
          self
            .list_concerned(api, *transition, told)
            .filter_map(|id| WokenTransition::new(self.definitions, id, wake.clone())),
        );
      }
    }

    // One state machine after another, each with what no event woke before its events, and the transitions of one
    // choice in the order they are evaluated.
    transitions.sort_by_key(|woken| (woken.instance, woken.wake.event, woken.id));
    // Several things that one condition reads may change in a tick, which wake it once.
    transitions.dedup_by(|next, kept| next.id == kept.id && next.wake.event.is_none());

    for choice in transitions.chunk_by(WokenTransition::is_choice_with) {
      let mut is_taken: bool = false;

      for woken in choice {
        trace.wake(LogicId::Transition(woken.id));
        is_taken = is_taken || self.evaluate(api, tick, woken, trace);
      }
    }
  }

  /// Takes the transition of `woken` when its state machine is in the state it leaves and its condition holds now.
  /// Returns whether that enters a state. One that completes an objective does so only as the last, by what waits for
  /// them all.
  fn evaluate(
    &self,
    api: &mut GameObjectApi<'_>,
    tick: &LogicTick,
    woken: &WokenTransition,
    trace: &mut LogicTrace,
  ) -> bool {
    let WokenTransition { instance, id, wake } = woken;
    let (instance, id): (StateMachineInstanceId, TransitionInstanceId) = (*instance, *id);
    let Some((state_machine, transition)) = self.definitions.find_transition(id.transition) else {
      return false;
    };
    let Some((row, state)) = api
      .context
      .logic
      .state_machines
      .find_declared(self.definitions, instance)
    else {
      return false;
    };

    if state.is_final || !transition.leaves(&state.name) || row.has_done(transition) {
      return false;
    }

    if transition.trigger == TransitionTrigger::Objectives && !row.has_done_all(state) {
      return false;
    }

    // What no event woke was woken in the state that a request left this tick.
    if wake.event.is_none() && row.entered == tick.time.now.tick {
      return false;
    }

    if let TransitionTrigger::After(time) = &transition.trigger
      && !tick.time.now.has_reached(tick.time.find_end(*time, row.get_entered()))
    {
      return false;
    }

    let next: Option<TransitionInstanceId> = transition.objective.as_ref().and_then(|_| {
      let (transition, _) = self
        .definitions
        .list_transitions(instance.state_machine, state)
        .find(|(_, transition)| transition.trigger == TransitionTrigger::Objectives)?;

      Some(TransitionInstanceId {
        transition,
        subject: id.subject,
      })
    });
    let mut wake: LogicWake = wake.clone();

    if let Some(subject) = id.subject {
      wake.fields = wake.fields.with_subject(subject);
    }

    let from: Option<String> = Some(state.name.clone());
    let ConditionReport { holds, terms } = api.evaluate(transition.condition.as_ref(), &wake, LogicId::Transition(id));

    if !holds {
      trace.fail(
        LogicId::Transition(id),
        FailedCondition {
          tick: tick.time.now.tick,
          cause: wake.cause,
          fields: wake.fields,
          terms,
        },
      );

      return false;
    }

    if let Some(objective) = &transition.objective {
      // Heard of the same event, so that one which entered the state in this tick may complete it too.
      let event: Option<u64> = wake.event;

      api.context.logic.state_machines.complete(instance, objective);
      trace.fire(
        LogicId::Transition(id),
        LogicFiring {
          tick: tick.time.now.tick,
          source: LogicSource::Objective {
            id: instance,
            state: transition.to.clone(),
            objective: objective.clone(),
          },
          cause: wake.cause,
          fields: wake.fields,
          terms,
          actions: Vec::new(),
        },
      );

      return next.is_some_and(|next| {
        let woken: WokenTransition = WokenTransition {
          instance,
          id: next,
          wake: LogicWake {
            event,
            ..LogicWake::new(LogicCause::Objectives)
          },
        };

        trace.wake(LogicId::Transition(next));

        self.evaluate(api, tick, &woken, trace)
      });
    }

    let rewards: &[QuestReward] = self
      .definitions
      .get(state_machine)
      .map_or(&[], |state_machine| state_machine.get_rewards(transition));
    let mut actions: Vec<LogicActionOutcome> = QuestReward::pay_all(rewards, api);

    actions.extend(api.run_actions(&transition.actions, &wake.fields));
    actions.extend(self.enter(api, tick, instance, &transition.to));

    trace.fire(
      LogicId::Transition(id),
      LogicFiring {
        tick: tick.time.now.tick,
        source: LogicSource::StateMachine {
          id: instance,
          from,
          to: transition.to.clone(),
        },
        cause: wake.cause,
        fields: wake.fields,
        terms,
        actions,
      },
    );

    true
  }

  /// Puts `id` in `state` and runs the actions of entering it.
  fn enter(
    &self,
    api: &mut GameObjectApi<'_>,
    tick: &LogicTick,
    id: StateMachineInstanceId,
    state: &str,
  ) -> Vec<LogicActionOutcome> {
    api.context.logic.state_machines.enter(id, state, tick.time.now);

    match self
      .definitions
      .get(id.state_machine)
      .and_then(|state_machine| state_machine.find_state(state))
    {
      Some(state) => api.run_actions(&state.enter, &id.to_fields()),
      None => Vec::new(),
    }
  }

  /// Returns the transitions out of the state of `id` whose trigger `is_woken` accepts.
  fn list_current(
    &self,
    api: &GameObjectApi<'_>,
    id: StateMachineInstanceId,
    is_woken: impl Fn(&DeclaredTransition) -> bool,
  ) -> Vec<TransitionInstanceId> {
    let Some((_, state)) = api.context.logic.state_machines.find_declared(self.definitions, id) else {
      return Vec::new();
    };

    self
      .definitions
      .list_transitions(id.state_machine, state)
      .filter(|(_, transition)| is_woken(transition))
      .map(|(transition, _)| TransitionInstanceId {
        transition,
        subject: id.subject,
      })
      .collect()
  }

  /// Returns the transitions that `changes`, all of one read, wake, each with a change that does. One that asks of its
  /// subject alone is woken for those the changes concern, and any other once for every subject.
  fn list_changed<'c>(
    &self,
    api: &GameObjectApi<'_>,
    changes: &'c [WorldChange],
  ) -> Vec<(TransitionInstanceId, &'c WorldChange)> {
    let Some(first) = changes.first() else {
      return Vec::new();
    };
    let of_subject: &[TransitionId] = self.definitions.list_by_read_of_subject(&first.read);
    let for_all = self
      .definitions
      .list_by_read(&first.read)
      .iter()
      .flat_map(|transition| self.list_instances(api, *transition));
    // Who carries an item is told, and not the bag it is in, which may be a subject too. No creature is in a bag.
    let in_bags = of_subject
      .iter()
      .filter(|_| matches!(first.read, WorldRead::Items(_)))
      .flat_map(|transition| self.list_instances(api, *transition))
      .filter(|id| {
        id.subject
          .is_some_and(|subject| !api.context.objects.get_creatures().contains(subject))
      });
    let concerned = changes.iter().flat_map(|change| {
      of_subject
        .iter()
        .filter_map(move |transition| Some((self.find_instance(api, *transition, change.object?)?, change)))
    });

    // The first change told for a transition is the cause that the trace keeps.
    concerned.chain(for_all.chain(in_bags).map(|id| (id, first))).collect()
  }

  /// Returns `transition` for `subject`, if its state machine has started for it.
  fn find_instance(
    &self,
    api: &GameObjectApi<'_>,
    transition: TransitionId,
    subject: ObjectId,
  ) -> Option<TransitionInstanceId> {
    let (state_machine, _) = self.definitions.find_transition(transition)?;
    let id: TransitionInstanceId = TransitionInstanceId {
      transition,
      subject: Some(subject),
    };

    api
      .context
      .logic
      .state_machines
      .get(id.get_instance(state_machine))
      .map(|_| id)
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
      .flat_map(|(state_machine, _)| api.context.logic.state_machines.list_instances(state_machine))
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
      .logic
      .event_definitions
      .get(event.event)
      .is_some_and(DeclaredEvent::has_subject);
    // Whether it is heard for its subject alone.
    let is_for_one: bool = is_about_somebody
      && self
        .definitions
        .find_transition(transition)
        .and_then(|(state_machine, _)| self.definitions.get(state_machine))
        .is_some_and(|state_machine| state_machine.has_subject);
    let concerned: Option<TransitionInstanceId> = event
      .fields
      .get_subject()
      .filter(|_| is_for_one)
      .and_then(|subject| self.find_instance(api, transition, subject));
    let all = (!is_for_one).then(|| self.list_instances(api, transition));

    concerned.into_iter().chain(all.into_iter().flatten())
  }

  /// Queues in `timers` the times that `id` waits for in its state, and none of its others.
  fn queue(&self, api: &GameObjectApi<'_>, timers: &mut LogicTimers, id: StateMachineInstanceId, tick: &LogicTick) {
    let current = api.context.logic.state_machines.find_declared(self.definitions, id);

    for (transition_id, transition) in self.definitions.iter_transitions(id.state_machine) {
      let deadline: Option<LogicDeadline> = current
        .filter(|(row, state)| !state.is_final && transition.leaves(&state.name) && !row.has_done(transition))
        .and_then(|(row, _)| Self::find_deadline(&transition.trigger, row.get_entered(), tick, tick.time.get_last()));

      timers.set(
        LogicId::Transition(TransitionInstanceId {
          transition: transition_id,
          subject: id.subject,
        }),
        deadline,
      );
    }
  }

  /// Returns the first end later than `after` of a time that `trigger` waits for in a state entered at `entered`. An
  /// earlier one was looked at in its tick.
  fn find_deadline(
    trigger: &TransitionTrigger,
    entered: LogicMoment,
    tick: &LogicTick,
    after: LogicMoment,
  ) -> Option<LogicDeadline> {
    match trigger {
      TransitionTrigger::After(time) => Some(tick.time.find_end(*time, entered)).filter(|end| !after.has_reached(*end)),
      TransitionTrigger::Interval(interval) => Some(tick.time.find_interval_end(*interval, entered, after)),
      TransitionTrigger::Condition
      | TransitionTrigger::Changed(_)
      | TransitionTrigger::Event(_)
      | TransitionTrigger::Objectives => None,
    }
  }
}
