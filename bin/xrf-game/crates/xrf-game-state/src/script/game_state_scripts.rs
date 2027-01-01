use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeSet;
use xrf_game_contract::Hit;
use xrf_game_facts::FactValues;
use xrf_game_objects::{ObjectId, ObjectTransfer};
use xrf_game_script::{
  AnsweredHits, GameActionCommand, GameActionError, GameObjectApi, GameQueryContext, LogicChanges, LogicEvent,
  LogicStep, LogicTimers, LogicTrace, RuleDefinitions, RuleStates, ScriptCombatContext, ScriptContext,
  ScriptEffectContext, ScriptEventKind, ScriptLogicContext, ScriptMovementContext, ScriptNavigationContext,
  ScriptObjectEvent, StateMachineValues,
};
use xrf_game_volumes::VolumeEvent;
use xrf_game_world::GameWorld;

use crate::script::game_creature_spawner::GameCreatureSpawner;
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

  /// Opens the world to scripts within the step of `tick` until the API is closed.
  pub(crate) fn open_scripts(&mut self, tick: u64) -> GameObjectApi<'_> {
    self.lend_scripts(tick, tick + 1)
  }

  /// Lends the world to scripts at `tick`, whose requests the systems act on from `effective_tick`.
  fn lend_scripts(&mut self, tick: u64, effective_tick: u64) -> GameObjectApi<'_> {
    let GameWorld {
      objects,
      player,
      random,
      stores,
    } = &mut self.world;
    let seed: u64 = random.get_seed();

    GameObjectApi::new(ScriptContext {
      objects,
      player: *player,
      facts: &mut self.progress.facts,
      fact_definitions: &self.static_data.facts,
      logic: ScriptLogicContext {
        definitions: self.static_data.get_logic(),
        state_machines: &mut self.progress.state_machines,
        event_definitions: &self.static_data.events,
        emitted_events: &mut self.progress.emitted_events,
      },
      volumes: &stores.volumes,
      random,
      stores: &mut stores.scripts,
      movement: ScriptMovementContext {
        intents: &stores.intents,
        character_bodies: &stores.character_bodies,
        movers: &stores.movers,
      },
      requests: &mut stores.requests,
      combat: ScriptCombatContext {
        damage_types: self.static_data.damage_types.get_names(),
        health_configs: &self.static_data.health,
        bodies: &stores.bodies,
        health: &mut stores.health,
        corpses: &mut stores.corpses,
        staggers: &self.static_data.staggers,
        explosion_definitions: &self.static_data.explosions,
        explosions: &mut stores.explosions,
        projectile_definitions: &self.static_data.projectiles,
        projectiles: &mut stores.projectiles,
        attacks: &mut stores.attacks,
        monster_attacks: &self.static_data.monster_attacks,
        weapon_holders: &mut stores.weapons.holders,
      },
      effects: ScriptEffectContext {
        definitions: &self.static_data.effects,
        requests: &mut stores.effect_requests,
        attribute_registry: &self.static_data.attributes,
        attributes: &mut stores.attributes,
      },
      navigation: ScriptNavigationContext {
        config: &self.static_data.navigation,
        patrols: &self.level.contents.patrols,
        mesh: self.level.navigation_mesh.as_deref(),
        stores: &mut stores.navigation,
      },
      callbacks: &mut self.script_callbacks,
      hooks: &self.hooks.scripts,
      handler_trace: &mut self.handler_trace,
      creature_types: &self.static_data.creature_types,
      inventory: self.static_data.get_inventory_mut(&mut stores.inventory, tick),
      creature_spawner: Box::new(GameCreatureSpawner {
        static_data: &self.static_data,
        character_hooks: &self.hooks.characters,
        custom_data: self.caches.custom_data_mut(),
        factions: &mut stores.factions,
        seed,
        tick,
      }),
      tick,
      effective_tick,
    })
  }

  /// Runs the action of `command` between ticks, through the API that rules and scripts run it with.
  ///
  /// # Errors
  ///
  /// Returns the reason the action is not done.
  pub(crate) fn run_action(&mut self, command: &GameActionCommand) -> Result<(), GameActionError> {
    let tick: u64 = self.progress.time.get_tick();

    self.lend_scripts(tick, tick).run_command(command)
  }

  /// Returns `hits` as the before-hit handlers of scripts leave them, apart from those a handler refused.
  pub(crate) fn ask_before_hits(&mut self, hits: Vec<Hit>, tick: u64) -> AnsweredHits {
    if !self.hooks.scripts.has_before_hit_handlers() {
      return AnsweredHits {
        kept: hits,
        refused: Vec::new(),
      };
    }

    self.open_scripts(tick).ask_before_hits(hits)
  }

  /// Fires the handlers of the tick's jumps and landings.
  pub(crate) fn fire_movement_handlers(&mut self, tick: u64) {
    if self.has_handlers_of(&[ScriptEventKind::Jumped, ScriptEventKind::Landed]) {
      let events: Vec<ScriptObjectEvent> = self.channels.list_movement_events().collect();

      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Fires the handlers of the tick's shots and jams.
  pub(crate) fn fire_weapon_handlers(&mut self, tick: u64) {
    if self.has_handlers_of(&[ScriptEventKind::WeaponFired, ScriptEventKind::WeaponJammed]) {
      let events: Vec<ScriptObjectEvent> = self.channels.list_weapon_events().collect();

      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Fires the handlers of the tick's refused hits, then those of its hits, then those of its deaths.
  pub(crate) fn fire_health_handlers(&mut self, tick: u64) {
    if self.has_handlers_of(&[
      ScriptEventKind::HitRefused,
      ScriptEventKind::Hit,
      ScriptEventKind::Death,
    ]) {
      let events: Vec<ScriptObjectEvent> = self.channels.list_health_events().collect();

      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Runs the binder update of every bound online object over the tick's `step`.
  pub(crate) fn step_script_update(&mut self, step: Duration, tick: u64) {
    self.open_scripts(tick).update_binders(step);
  }

  /// Fires the handlers of items that changed holder and of volumes entered and exited, then runs the world's rules
  /// and state machines on the tick's events, what changed since they last ran and the time.
  ///
  /// Facts let go of the objects that left the game before it only once all has run, as the events may be about them.
  pub(crate) fn step_logic(&mut self, step: Duration, tick: u64) {
    let gone: BTreeSet<ObjectId> = self.progress.facts.list_gone(&self.world.objects);
    let transfers: Vec<ObjectTransfer> = std::mem::take(&mut self.progress.transfers);
    let life_changes: Vec<ObjectId> = std::mem::take(&mut self.progress.life_changes);
    let volume_events: Vec<VolumeEvent> = self.channels.volume_events.get().to_vec();
    let emitted: Vec<LogicEvent> = std::mem::take(&mut self.progress.emitted_events);

    let told: Vec<ScriptObjectEvent> = Self::list_item_and_volume_events(&transfers, &volume_events).collect();

    if self.has_handlers_of(&[
      ScriptEventKind::ItemAdded,
      ScriptEventKind::ItemRemoved,
      ScriptEventKind::VolumeEntered,
      ScriptEventKind::VolumeExited,
    ]) {
      self.open_scripts(tick).fire_all(&told);
    }

    let events: Vec<LogicEvent> = self.list_logic_events(&told, emitted);

    self.run_logic(
      LogicChanges {
        transfers: &transfers,
        life_changes: &life_changes,
        volume_events: &volume_events,
        events: &events,
      },
      step,
      tick,
    );
    self.progress.facts.forget(&gone);
  }

  /// Returns the events of the tick that a rule or a state machine waits for: those of its channels, then `told`,
  /// the items' and volumes', and then those `emitted` in the last tick.
  fn list_logic_events(&self, told: &[ScriptObjectEvent], emitted: Vec<LogicEvent>) -> Vec<LogicEvent> {
    let data: &GameStaticData = &self.static_data;

    if !data.world_rules.has_events() && !data.state_machines.has_events() {
      return Vec::new();
    }

    let hear = |told: &ScriptObjectEvent| data.events.hear(told, |event| data.get_logic().waits_for(event));

    self
      .channels
      .list_script_events()
      .filter_map(|told| hear(&told))
      .chain(told.iter().filter_map(hear))
      .chain(emitted)
      .collect()
  }

  /// Runs the world's rules and state machines on `changes` and the time.
  fn run_logic(&mut self, changes: LogicChanges<'_>, step: Duration, tick: u64) {
    let rules: Arc<RuleDefinitions> = Arc::clone(&self.static_data.world_rules);
    // Taken out while the logic runs, as its actions are lent the rest of the game.
    let mut states: RuleStates = std::mem::take(&mut self.progress.world_rules);
    let mut timers: LogicTimers = std::mem::take(&mut self.logic_timers);
    let mut trace: LogicTrace = std::mem::take(&mut self.logic_trace);

    LogicStep {
      rules: &rules,
      states: &mut states,
      timers: &mut timers,
      trace: &mut trace,
      changes,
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

  /// Returns whether a script may hear one of `events`: by a handler, or by any callback set on an object.
  fn has_handlers_of(&self, events: &[ScriptEventKind]) -> bool {
    !self.script_callbacks.is_empty() || self.hooks.scripts.has_handlers_of(events)
  }
}
