use std::time::Duration;

use crate::api::game_object_api::GameObjectApi;
use crate::event::script_object_event::ScriptObjectEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_step::{RuleStep, WokenRule};
use crate::logic::state::rule_states::RuleStates;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_step::{StateMachineStep, StateMachineWakes};
use crate::logic::state_machine::run::state_machine_timers::StateMachineTimers;
use crate::logic::trace::logic_trace::LogicTrace;

/// Step of the world's logic: wakes the rules and the transitions of state machines whose trigger the tick brought,
/// then runs the rules and after them the state machines.
///
/// What is woken is fixed before any of it runs. Each is judged on what those before it left, so of two rules guarded
/// by one fact, which each clears, one runs. A fact set or a state entered wakes others on the next tick, so no chain
/// runs within a tick.
pub struct LogicStep<'s> {
  pub rules: &'s RuleDefinitions,
  pub states: &'s mut RuleStates,
  pub timers: &'s mut StateMachineTimers,
  pub trace: &'s mut LogicTrace,
  /// Events of the tick, in the order told.
  pub events: &'s [ScriptObjectEvent],
  /// Simulated time of a tick.
  pub step: Duration,
}

impl LogicStep<'_> {
  /// Runs the tick's logic on the game `api` lends, and ends its yield.
  pub fn run(self, mut api: GameObjectApi<'_>) {
    let definitions: &StateMachineDefinitions = api.context.state_machine_definitions;
    let tick: LogicTick<'_> = LogicTick::take(&mut api, self.events, self.step);
    let mut rules: RuleStep<'_> = RuleStep {
      rules: self.rules,
      states: self.states,
    };
    let mut state_machines: StateMachineStep<'_> = StateMachineStep {
      definitions,
      timers: self.timers,
    };
    let woken: Vec<WokenRule> = rules.wake(&tick);
    let wakes: StateMachineWakes = state_machines.wake(&mut api, &tick);

    rules.run(&mut api, woken, self.trace);
    state_machines.run(&mut api, &tick, wakes, self.trace);
    api.close();
  }
}
