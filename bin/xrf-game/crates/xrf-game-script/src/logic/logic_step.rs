use std::time::Duration;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_changes::LogicChanges;
use crate::logic::logic_event::LogicEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_step::RuleStep;
use crate::logic::rule::woken_rule::WokenRule;
use crate::logic::state::rule_states::RuleStates;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_step::StateMachineStep;
use crate::logic::state_machine::run::state_machine_wakes::StateMachineWakes;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::logic_timers::LogicTimers;

/// Step of the world's logic: wakes the rules and the transitions of state machines whose trigger the tick brought,
/// then runs the rules and after them the state machines.
///
/// What is woken is fixed before any of it runs. Each is evaluated on what those before it left, so of two rules
/// guarded by one fact, which each clears, one runs. A fact set or a state entered wakes others on the next tick, so no
/// chain runs within a tick.
pub struct LogicStep<'s> {
  pub rules: &'s RuleDefinitions,
  pub states: &'s mut RuleStates,
  pub timers: &'s mut LogicTimers,
  pub trace: &'s mut LogicTrace,
  pub changes: LogicChanges<'s>,
  /// Simulated time of a tick.
  pub step: Duration,
}

impl LogicStep<'_> {
  /// Runs the tick's logic on the game `api` lends, and ends its yield.
  pub fn run(self, mut api: GameObjectApi<'_>) {
    let definitions: &StateMachineDefinitions = api.context.logic.definitions.state_machines;
    let timers: &mut LogicTimers = self.timers;
    let mut tick: LogicTick = LogicTick::take(&mut api, &self.changes, self.step);
    let mut rules: RuleStep<'_> = RuleStep {
      rules: self.rules,
      states: self.states,
    };
    let state_machines: StateMachineStep<'_> = StateMachineStep { definitions };

    if !timers.is_built {
      rules.queue_all(timers, &tick);
      state_machines.start_all(&mut api, timers, &tick);
      timers.is_built = true;
    }

    state_machines.queue_entered(&api, timers, &tick);
    tick.due = timers.take_due(tick.number);

    let woken: Vec<WokenRule> = rules.wake(timers, &tick);
    let wakes: StateMachineWakes = state_machines.wake(&mut api, timers, &tick);

    rules.run(&mut api, woken, self.trace);
    state_machines.run(&mut api, &tick, wakes, self.trace);

    if api.context.logic.emitted_events.len() >= LogicEvent::MAX_EMITTED && !self.trace.is_flood_told {
      self.trace.is_flood_told = true;
      Self::tell_flood(self.rules, definitions, self.trace);
    }

    api.close();
  }

  /// Logs that actions emitted more events than a tick takes. Once in a game, as it would go on every tick.
  fn tell_flood(rules: &RuleDefinitions, state_machines: &StateMachineDefinitions, trace: &LogicTrace) {
    let latest: Option<&str> = trace
      .iter()
      .next()
      .and_then(|firing| firing.source.find_name(rules, state_machines));

    log::error!(
      "The world's logic emitted {} events in a tick, the most that wait for the next, and lost the rest. '{}' ran \
       last: rules or state machines emit what they run at. 'logic stats' lists those that run most",
      LogicEvent::MAX_EMITTED,
      latest.unwrap_or_default()
    );
  }
}
