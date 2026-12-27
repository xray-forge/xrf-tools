use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::Hit;
use xrf_game_facts::FactValues;
use xrf_game_movement::MoverEvent;
use xrf_game_script::{
  GameObjectApi, GameQueryContext, LogicStep, LogicTrace, RuleDefinitions, RuleStates, ScriptContext,
  ScriptObjectEvent, StateMachineTimers, StateMachineValues,
};
use xrf_game_world::GameWorld;

use crate::state::game_state::GameState;

impl GameState {
  /// Returns the game as conditions and value queries read it.
  pub fn get_query_context(&self) -> GameQueryContext<'_> {
    GameQueryContext {
      objects: &self.world.objects,
      player: self.world.player,
      facts: FactValues::new(&self.static_data.facts, &self.progress.facts),
      state_machines: StateMachineValues::new(&self.static_data.state_machines, &self.progress.state_machines),
    }
  }

  /// Opens the world to scripts at `tick` until the API is closed.
  pub(crate) fn open_scripts(&mut self, tick: u64) -> GameObjectApi<'_> {
    let GameWorld {
      objects,
      player,
      random,
      stores,
    } = &mut self.world;

    GameObjectApi::new(ScriptContext {
      objects,
      player: *player,
      facts: &mut self.progress.facts,
      fact_definitions: &self.static_data.facts,
      state_machines: &mut self.progress.state_machines,
      state_machine_definitions: &self.static_data.state_machines,
      random,
      stores: &mut stores.scripts,
      requests: &mut stores.requests,
      killed: &mut stores.health.killed,
      callbacks: &mut self.script_callbacks,
      hooks: &self.hooks.scripts,
      items: &self.static_data.items,
      tick,
    })
  }

  /// Returns `hits` as the before-hit guards of their targets' classes leave them, without those a guard refused.
  pub(crate) fn guard_hits(&mut self, hits: Vec<Hit>, tick: u64) -> Vec<Hit> {
    self.open_scripts(tick).guard_hits(hits)
  }

  /// Tells the movement listeners of the actor's jumps and landings this tick.
  pub(crate) fn tell_movement(&mut self, tick: u64) {
    // Copied, as scripts take the state while they hear of them; most ticks have none.
    let events: Vec<MoverEvent> = self.channels.movement_events.get().to_vec();

    self.open_scripts(tick).tell_movement(&events);
  }

  /// Fires the callbacks of the tick's shots and jams.
  pub(crate) fn fire_weapon_callbacks(&mut self, tick: u64) {
    if self.has_script_callbacks() {
      let events: Vec<ScriptObjectEvent> = self.channels.list_weapon_events().collect();

      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Fires the callbacks of the tick's hits, then those of its deaths.
  pub(crate) fn fire_health_callbacks(&mut self, tick: u64) {
    if self.has_script_callbacks() {
      let events: Vec<ScriptObjectEvent> = self.channels.list_health_events().collect();

      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Runs the binder update of every bound online object over the tick's `step`.
  pub(crate) fn step_script_update(&mut self, step: Duration, tick: u64) {
    self.open_scripts(tick).update_binders(step);
  }

  /// Runs the world's rules and state machines on the tick's events, what changed since they last ran and the time.
  pub(crate) fn step_logic(&mut self, step: Duration, tick: u64) {
    let rules: Arc<RuleDefinitions> = Arc::clone(&self.static_data.world_rules);
    let events: Vec<ScriptObjectEvent> = if rules.has_events() || self.static_data.state_machines.has_events() {
      self.channels.list_script_events().collect()
    } else {
      Vec::new()
    };
    // Taken out while the logic runs, as its actions are lent the rest of the game.
    let mut states: RuleStates = std::mem::take(&mut self.progress.world_rules);
    let mut timers: StateMachineTimers = std::mem::take(&mut self.state_machine_timers);
    let mut trace: LogicTrace = std::mem::take(&mut self.logic_trace);

    LogicStep {
      rules: &rules,
      states: &mut states,
      timers: &mut timers,
      trace: &mut trace,
      events: &events,
      step,
    }
    .run(self.open_scripts(tick));

    self.progress.world_rules = states;
    self.state_machine_timers = timers;
    self.logic_trace = trace;
  }

  /// Returns whether any callback is set, on an object or globally.
  fn has_script_callbacks(&self) -> bool {
    !self.script_callbacks.is_empty() || self.hooks.scripts.has_callbacks()
  }
}
