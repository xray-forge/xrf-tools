use xrf_game_expression::{ConditionReport, ExpressionFields};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::event::declaration::declared_event::DeclaredEvent;
use crate::logic::logic_event::LogicEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::quest::quest_reward::QuestReward;
use crate::logic::quest::started_quests::StartedQuests;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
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
/// each in the state that the one before left it in, and last runs out of its quest's deadline. For each it takes the
/// first transition whose condition holds, so events of one tick lead where they would on ticks of their own, and state
/// machines that move each other never loop within one.
pub(crate) struct StateMachineStep<'s> {
  pub(crate) definitions: &'s StateMachineDefinitions,
  /// Quests started with parameters, each of which is read from here and not from the definitions.
  pub(crate) started: &'s StartedQuests,
}

impl<'s> StateMachineStep<'s> {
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
      let Some((instance, transition)) = self.find_transition(*id) else {
        continue;
      };
      let cause: LogicCause = match transition.trigger {
        TransitionTrigger::After(_) | TransitionTrigger::Deadline(_) => LogicCause::After,
        _ => LogicCause::Interval,
      };

      add(&mut [*id].into_iter(), &LogicWake::new(cause));

      if let Some(row) = api.context.logic.state_machines.get(instance) {
        let deadline: Option<LogicDeadline> = if row.has_done(transition) {
          None
        } else {
          Self::find_deadline(&transition.trigger, row, tick, tick.time.now)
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
    for StateMachineRequest { id, state, start } in wakes.requests {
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

      let row: Option<&StateMachineInstance> = api.context.logic.state_machines.get(id);

      // One started with parameters is gone once it ends.
      if id.number.is_some() && row.is_none() {
        continue;
      }

      let from: Option<String> = row.map(|row| row.state.clone());
      let fields: ExpressionFields = row.map_or_else(|| id.to_fields(), StateMachineInstance::to_fields);
      let declared: Option<&DeclaredStateMachine> = self.get_declared(id);
      let start: Option<&DeclaredTransition> = declared.zip(start).and_then(|(quest, start)| {
        quest
          .transitions
          .iter()
          .find(|transition| transition.from.as_ref() == Some(&quest.initial) && transition.name == start)
      });
      let rewards: &[QuestReward] = match (declared, start) {
        (Some(quest), Some(start)) => quest.get_rewards(start),
        (Some(declared), None) => declared.find_state(&state).map_or(&[], |state| &state.rewards),
        (None, _) => &[],
      };
      let mut actions: Vec<LogicActionOutcome> = QuestReward::pay_all(rewards, api);

      if let Some(start) = start {
        actions.extend(api.run_actions(&start.actions, &fields));
      }

      actions.extend(self.enter(api, tick, id, &state));

      trace.push(LogicFiring {
        tick: tick.time.now.tick,
        source: LogicSource::StateMachine { id, from, to: state },
        cause: LogicCause::Request,
        fields,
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

    // One state machine after another, each with what no event woke before its events and a deadline last, and the
    // transitions of one choice in the order they are evaluated.
    transitions.sort_by_key(|woken| (woken.instance, woken.is_deadline, woken.wake.event, woken.id));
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
    let WokenTransition { instance, id, wake, .. } = woken;
    let (instance, id): (StateMachineInstanceId, TransitionInstanceId) = (*instance, *id);
    let Some((_, transition)) = self.find_transition(id) else {
      return false;
    };
    let Some((row, state)) = self.find_state(api, instance) else {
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

    if let TransitionTrigger::After(time) | TransitionTrigger::Deadline(time) = &transition.trigger
      && !tick
        .time
        .now
        .has_reached(tick.time.find_end(*time, row.get_origin(&transition.trigger)))
    {
      return false;
    }

    let next: Option<TransitionInstanceId> = transition.objective.as_ref().and_then(|_| {
      self
        .list_transitions(instance)
        .find(|(_, transition)| transition.trigger == TransitionTrigger::Objectives && transition.leaves(&state.name))
        .map(|(next, _)| next)
    });
    let mut wake: LogicWake = wake.clone();

    if let Some(subject) = id.subject {
      wake.fields = wake.fields.with_subject(subject);
    }

    wake.fields = wake.fields.with(&row.values);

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
          is_deadline: false,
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
      .get_declared(instance)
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

  /// Puts `id` in `state` and runs the actions of entering it. A quest started with parameters is forgotten once it
  /// ends.
  fn enter(
    &self,
    api: &mut GameObjectApi<'_>,
    tick: &LogicTick,
    id: StateMachineInstanceId,
    state: &str,
  ) -> Vec<LogicActionOutcome> {
    api.context.logic.state_machines.enter(id, state, tick.time.now);

    let Some((row, state)) = self.find_state(api, id) else {
      return Vec::new();
    };
    let fields: ExpressionFields = row.to_fields();
    let actions: Vec<LogicActionOutcome> = api.run_actions(&state.enter, &fields);

    if state.is_final && id.number.is_some() {
      api.context.logic.state_machines.remove(id);
    }

    actions
  }

  /// Returns `id` as it is declared, with its own values in a quest started with parameters.
  fn get_declared(&self, id: StateMachineInstanceId) -> Option<&'s DeclaredStateMachine> {
    self.started.get(id).or_else(|| self.definitions.get(id.state_machine))
  }

  /// Returns the row of `id` with its state as it is declared.
  fn find_state<'a>(
    &self,
    api: &'a GameObjectApi<'_>,
    id: StateMachineInstanceId,
  ) -> Option<(&'a StateMachineInstance, &'s DeclaredState)> {
    let row: &StateMachineInstance = api.context.logic.state_machines.get(id)?;

    Some((row, self.get_declared(id)?.find_state(&row.state)?))
  }

  /// Returns the state machine of `id`, and the transition as it is declared for it.
  fn find_transition(&self, id: TransitionInstanceId) -> Option<(StateMachineInstanceId, &'s DeclaredTransition)> {
    let (state_machine, transition) = self.definitions.find_transition(id.transition)?;
    let instance: StateMachineInstanceId = id.get_instance(state_machine);

    if id.number.is_none() {
      return Some((instance, transition));
    }

    let (_, transition) = self.list_transitions(instance).find(|(other, _)| *other == id)?;

    Some((instance, transition))
  }

  /// Returns every transition of `id`, in the order they are evaluated. Those of a quest started with parameters stand
  /// in the same order as its definition's.
  fn list_transitions(
    &self,
    id: StateMachineInstanceId,
  ) -> impl Iterator<Item = (TransitionInstanceId, &'s DeclaredTransition)> {
    self
      .definitions
      .iter_transitions(id.state_machine)
      .map(move |(number, _)| TransitionInstanceId::new(number, id))
      .zip(
        self
          .get_declared(id)
          .into_iter()
          .flat_map(|declared| &declared.transitions),
      )
  }

  /// Returns the transitions out of the state of `id` whose trigger `is_woken` accepts.
  fn list_current(
    &self,
    api: &GameObjectApi<'_>,
    id: StateMachineInstanceId,
    is_woken: impl Fn(&DeclaredTransition) -> bool,
  ) -> Vec<TransitionInstanceId> {
    let Some((_, state)) = self.find_state(api, id) else {
      return Vec::new();
    };

    self
      .list_transitions(id)
      .filter(|(_, transition)| !state.is_final && transition.leaves(&state.name) && is_woken(transition))
      .map(|(transition, _)| transition)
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
      .flat_map(|transition| self.list_instances(api, *transition))
      .chain(self.started.list_by_read(&first.read));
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
      number: None,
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
      .map(move |row| TransitionInstanceId::new(transition, row.id))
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
    let current = self.find_state(api, id);

    for (transition_id, transition) in self.list_transitions(id) {
      let deadline: Option<LogicDeadline> = current
        .filter(|(row, state)| !state.is_final && transition.leaves(&state.name) && !row.has_done(transition))
        .and_then(|(row, _)| Self::find_deadline(&transition.trigger, row, tick, tick.time.get_last()));

      timers.set(LogicId::Transition(transition_id), deadline);
    }
  }

  /// Returns the first end later than `after` of a time that `trigger` waits for in the state of `row`. An
  /// earlier one was looked at in its tick.
  fn find_deadline(
    trigger: &TransitionTrigger,
    row: &StateMachineInstance,
    tick: &LogicTick,
    after: LogicMoment,
  ) -> Option<LogicDeadline> {
    let origin: LogicMoment = row.get_origin(trigger);

    match trigger {
      TransitionTrigger::After(time) | TransitionTrigger::Deadline(time) => {
        Some(tick.time.find_end(*time, origin)).filter(|end| !after.has_reached(*end))
      }
      TransitionTrigger::Interval(interval) => Some(tick.time.find_interval_end(*interval, origin, after)),
      TransitionTrigger::Condition
      | TransitionTrigger::Changed(_)
      | TransitionTrigger::Event(_)
      | TransitionTrigger::Objectives => None,
    }
  }
}
