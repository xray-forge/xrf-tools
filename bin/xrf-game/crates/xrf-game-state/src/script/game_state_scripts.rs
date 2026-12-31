use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::Hit;
use xrf_game_facts::FactValues;
use xrf_game_movement::MoverEvent;
use xrf_game_objects::{ObjectId, ObjectTransfer};
use xrf_game_script::{
  GameActionCommand, GameActionError, GameObjectApi, GameQueryContext, LogicChanges, LogicEvent, LogicStep,
  LogicTimers, LogicTrace, RuleDefinitions, RuleStates, ScriptContext, ScriptObjectEvent, StateMachineValues,
};
use xrf_game_volumes::VolumeEvent;
use xrf_game_world::GameWorld;

use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;

impl GameState {
  /// Returns the game as conditions and value queries read it.
  pub fn get_query_context(&self) -> GameQueryContext<'_> {
    GameQueryContext {
      objects: &self.world.objects,
      player: self.world.player,
      facts: FactValues::new(&self.static_data.facts, &self.progress.facts),
      state_machines: StateMachineValues::new(&self.static_data.state_machines, &self.progress.state_machines),
      volumes: &self.world.stores.volumes,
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
      rule_definitions: &self.static_data.world_rules,
      event_definitions: &self.static_data.events,
      emitted_events: &mut self.progress.emitted_events,
      volumes: &stores.volumes,
      random,
      stores: &mut stores.scripts,
      intents: &stores.intents,
      character_bodies: &stores.character_bodies,
      staggers: &self.static_data.staggers,
      requests: &mut stores.requests,
      killed: &mut stores.health.killed,
      callbacks: &mut self.script_callbacks,
      hooks: &self.hooks.scripts,
      creature_types: &self.static_data.creature_types,
      items: &self.static_data.items,
      inventory_config: &self.static_data.inventory,
      inventory_stores: &mut stores.inventory,
      tick,
    })
  }

  /// Runs the action of `command` between ticks, through the API that rules and scripts run it with.
  ///
  /// # Errors
  ///
  /// Returns the reason the action is not done.
  pub(crate) fn run_action(&mut self, command: &GameActionCommand) -> Result<(), GameActionError> {
    self.open_scripts(self.progress.time.get_tick()).run_command(command)
  }

  /// Returns `hits` as the before-hit guards of their targets' types leave them, without those a guard refused.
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

  /// Fires the callbacks of items that changed holder and of volumes entered and exited, then runs the world's rules
  /// and state machines on the tick's events, what changed since they last ran and the time.
  pub(crate) fn step_logic(&mut self, step: Duration, tick: u64) {
    let rules: Arc<RuleDefinitions> = Arc::clone(&self.static_data.world_rules);
    let transfers: Vec<ObjectTransfer> = std::mem::take(&mut self.progress.transfers);
    let life_changes: Vec<ObjectId> = std::mem::take(&mut self.progress.life_changes);
    let volume_events: Vec<VolumeEvent> = self.channels.volume_events.get().to_vec();
    let emitted: Vec<LogicEvent> = std::mem::take(&mut self.progress.emitted_events);

    let has_callbacks: bool = self.has_script_callbacks();
    let has_waiting: bool = rules.has_events() || self.static_data.state_machines.has_events();
    let told: Vec<ScriptObjectEvent> = if has_callbacks || has_waiting {
      Self::list_item_and_volume_events(&transfers, &volume_events).collect()
    } else {
      Vec::new()
    };

    if has_callbacks {
      self.open_scripts(tick).fire_all(&told);
    }

    let events: Vec<LogicEvent> = if has_waiting {
      let data: &GameStaticData = &self.static_data;
      let hear = |told: &ScriptObjectEvent| data.events.hear(told, |event| data.waits_for(event));
      let earlier = self.channels.list_script_events().filter_map(|told| hear(&told));

      earlier.chain(told.iter().filter_map(hear)).chain(emitted).collect()
    } else {
      Vec::new()
    };

    // Taken out while the logic runs, as its actions are lent the rest of the game.
    let mut states: RuleStates = std::mem::take(&mut self.progress.world_rules);
    let mut timers: LogicTimers = std::mem::take(&mut self.logic_timers);
    let mut trace: LogicTrace = std::mem::take(&mut self.logic_trace);

    LogicStep {
      rules: &rules,
      states: &mut states,
      timers: &mut timers,
      trace: &mut trace,
      changes: LogicChanges {
        transfers: &transfers,
        life_changes: &life_changes,
        volume_events: &volume_events,
        events: &events,
      },
      step,
    }
    .run(self.open_scripts(tick));

    self.progress.world_rules = states;
    self.logic_timers = timers;
    self.logic_trace = trace;
  }

  /// Returns the events of `transfers`, then those of `volumes`.
  fn list_item_and_volume_events(
    transfers: &[ObjectTransfer],
    volumes: &[VolumeEvent],
  ) -> impl Iterator<Item = ScriptObjectEvent> {
    transfers
      .iter()
      .flat_map(ScriptObjectEvent::list_transfer)
      .chain(volumes.iter().map(ScriptObjectEvent::of_volume))
  }

  /// Returns whether any callback is set, on an object or globally.
  fn has_script_callbacks(&self) -> bool {
    !self.script_callbacks.is_empty() || self.hooks.scripts.has_callbacks()
  }
}
