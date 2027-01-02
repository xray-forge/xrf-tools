use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_changes::LogicChanges;
use crate::logic::logic_tick::LogicTick;
use crate::logic::quest::started_quests::StartedQuests;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_step::RuleStep;
use crate::logic::rule::woken_rule::WokenRule;
use crate::logic::state::rule_states::RuleStates;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::state_machine_step::StateMachineStep;
use crate::logic::state_machine::run::state_machine_wakes::StateMachineWakes;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::logic_time::LogicTime;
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
  pub started: &'s mut StartedQuests,
  pub timers: &'s mut LogicTimers,
  pub trace: &'s mut LogicTrace,
  pub changes: LogicChanges<'s>,
  pub time: LogicTime,
}

impl LogicStep<'_> {
  /// Runs the tick's logic on the game `api` lends, and ends its yield.
  pub fn run(self, mut api: GameObjectApi<'_>) {
    let definitions: &StateMachineDefinitions = api.context.logic.definitions.state_machines;
    let timers: &mut LogicTimers = self.timers;
    let mut tick: LogicTick = LogicTick::take(&mut api, &self.changes, self.time);
    let mut rules: RuleStep<'_> = RuleStep {
      rules: self.rules,
      states: self.states,
    };
    // After a load every quest is read anew.
    let quests: Vec<StateMachineInstanceId> = if timers.is_built {
      tick.state_machines.iter().chain(&tick.redefined).copied().collect()
    } else {
      api.context.logic.state_machines.iter().map(|row| row.id).collect()
    };

    self.started.update(&mut api, quests, self.trace);

    let state_machines: StateMachineStep<'_> = StateMachineStep {
      definitions,
      started: self.started,
    };

    if !timers.is_built {
      rules.queue_all(timers, &tick);
      state_machines.start_all(&mut api, timers, &tick);
      timers.is_built = true;
    }

    state_machines.queue_entered(&api, timers, &tick);
    tick.due = timers.take_due(tick.time.now);

    let woken: Vec<WokenRule> = rules.wake(timers, &tick);
    let wakes: StateMachineWakes = state_machines.wake(&mut api, timers, &tick);

    rules.run(&mut api, woken, self.trace);
    state_machines.run(&mut api, &tick, wakes, self.trace);

    for failure in self.trace.take_failures() {
      log::log!(failure.get_level(), "{}", failure.describe(self.rules, definitions));
    }

    api.close();
  }
}
