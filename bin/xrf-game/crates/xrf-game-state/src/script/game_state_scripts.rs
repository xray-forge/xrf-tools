use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeSet;
use xrf_game_contract::Hit;
use xrf_game_facts::FactValues;
use xrf_game_objects::{ObjectId, ObjectTransfer};
use xrf_game_script::{
  AnsweredHits, EmittedEvent, GameActionCommand, GameActionError, GameObjectApi, GameQueryContext, LogicChanges,
  LogicEvent, LogicStep, LogicTime, LogicTimers, LogicTrace, RuleDefinitions, RuleStates, ScriptCombatContext,
  ScriptContext, ScriptEffectContext, ScriptEvent, ScriptEventKind, ScriptLogicContext, ScriptMovementContext,
  ScriptNavigationContext, StartedQuests, StateMachineValues,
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
      money: &self.world.stores.inventory.money,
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
    if !self.hooks.scripts.has_before_hit_handlers(&self.world.stores.scripts) {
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
      let events: Vec<ScriptEvent> = self.channels.list_movement_events().collect();

      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Fires the handlers of the tick's shots and jams.
  pub(crate) fn fire_weapon_handlers(&mut self, tick: u64) {
    if self.has_handlers_of(&[ScriptEventKind::WeaponFired, ScriptEventKind::WeaponJammed]) {
      let events: Vec<ScriptEvent> = self.channels.list_weapon_events().collect();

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
      let events: Vec<ScriptEvent> = self.channels.list_health_events().collect();

      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Runs the binder update of every bound online object over the tick's `step`.
  pub(crate) fn step_script_update(&mut self, step: Duration, tick: u64) {
    self.open_scripts(tick).update_binders(step);
  }

  /// Fires the handlers of items that changed holder, of volumes entered and exited and of the events emitted before
  /// this tick, then runs the world's rules and state machines on the tick's events, what changed since they last ran
  /// and the time.
  ///
  /// Facts let go of the objects that left the game before it only once all has run, as the events may be about them.
  pub(crate) fn step_logic(&mut self, step: Duration, tick: u64) {
    let time: LogicTime = self.progress.time.get_logic_time(tick, step);
    let gone: BTreeSet<ObjectId> = self.progress.facts.list_gone(&self.world.objects);
    let transfers: Vec<ObjectTransfer> = std::mem::take(&mut self.progress.transfers);
    let life_changes: Vec<ObjectId> = std::mem::take(&mut self.progress.life_changes);
    let volume_events: Vec<VolumeEvent> = self.channels.volume_events.get().to_vec();
    let emitted: Vec<LogicEvent> = self.take_emitted_events(tick, step);
    let told: Vec<ScriptEvent> = Self::list_item_and_volume_events(&transfers, &volume_events).collect();

    if self.has_handlers_of(&[
      ScriptEventKind::ItemAdded,
      ScriptEventKind::ItemRemoved,
      ScriptEventKind::VolumeEntered,
      ScriptEventKind::VolumeExited,
    ]) {
      self.open_scripts(tick).fire_all(&told);
    }

    self.fire_declared_handlers(&emitted, tick);

    let events: Vec<LogicEvent> = self.list_logic_events(&told, emitted);

    self.run_logic(
      LogicChanges {
        transfers: &transfers,
        life_changes: &life_changes,
        volume_events: &volume_events,
        events: &events,
      },
      time,
    );
    self.progress.facts.forget(&gone);
  }

  /// Takes the emitted events that are due at `tick`, of length `step`, in the order emitted and as they are told now.
  /// One that cannot be told any more is dropped, and the log tells why.
  fn take_emitted_events(&mut self, tick: u64, step: Duration) -> Vec<LogicEvent> {
    let due: Vec<EmittedEvent> = self
      .progress
      .emitted_events
      .extract_if(.., |emitted| emitted.find_end(step) <= tick)
      .collect();

    due
      .iter()
      .filter_map(|emitted| {
        self
          .static_data
          .events
          .deliver(emitted, |entity| self.world.objects.get_records().contains(entity))
          .inspect_err(|error| log::warn!("An emitted event is dropped, as what it tells of has changed: {error}"))
          .ok()
      })
      .collect()
  }

  /// Fires the handlers of those of `emitted` that definitions declare. The game's own are fired as they happen.
  fn fire_declared_handlers(&mut self, emitted: &[LogicEvent], tick: u64) {
    let events: Vec<ScriptEvent> = emitted
      .iter()
      .filter(|told| {
        self
          .static_data
          .events
          .get(told.event)
          .is_some_and(|event| event.native.is_none() && self.hooks.scripts.handles(&event.name))
      })
      .map(|told| ScriptEvent::Declared(told.clone()))
      .collect();

    if !events.is_empty() {
      self.open_scripts(tick).fire_all(&events);
    }
  }

  /// Returns the events of the tick that a rule or a state machine waits for: those of its channels, then `told`,
  /// the items' and volumes', and then those `emitted` before it.
  fn list_logic_events(&self, told: &[ScriptEvent], emitted: Vec<LogicEvent>) -> Vec<LogicEvent> {
    let data: &GameStaticData = &self.static_data;

    if !data.world_rules.has_events() && !data.state_machines.has_events() {
      return Vec::new();
    }

    let hear = |told: &ScriptEvent| data.events.hear(told, |event| data.get_logic().waits_for(event));

    self
      .channels
      .list_script_events()
      .filter_map(|told| hear(&told))
      .chain(told.iter().filter_map(hear))
      .chain(
        emitted
          .into_iter()
          .filter(|event| data.get_logic().waits_for(event.event)),
      )
      .collect()
  }

  /// Runs the world's rules and state machines on `changes` and the time.
  fn run_logic(&mut self, changes: LogicChanges<'_>, time: LogicTime) {
    let rules: Arc<RuleDefinitions> = Arc::clone(&self.static_data.world_rules);
    // Taken out while the logic runs, as its actions are lent the rest of the game.
    let mut states: RuleStates = std::mem::take(&mut self.progress.world_rules);
    let mut started: StartedQuests = std::mem::take(&mut self.started_quests);
    let mut timers: LogicTimers = std::mem::take(&mut self.logic_timers);
    let mut trace: LogicTrace = std::mem::take(&mut self.logic_trace);

    LogicStep {
      rules: &rules,
      states: &mut states,
      started: &mut started,
      timers: &mut timers,
      trace: &mut trace,
      changes,
      time,
    }
    .run(self.open_scripts(time.now.tick));

    self.progress.world_rules = states;
    self.started_quests = started;
    self.logic_timers = timers;
    self.logic_trace = trace;
  }

  /// Returns the events of `transfers`, then those of `volumes`.
  fn list_item_and_volume_events(
    transfers: &[ObjectTransfer],
    volumes: &[VolumeEvent],
  ) -> impl Iterator<Item = ScriptEvent> {
    transfers
      .iter()
      .flat_map(ScriptEvent::list_transfer)
      .chain(volumes.iter().map(ScriptEvent::of_volume))
  }

  /// Returns whether a handler may hear one of `events`.
  fn has_handlers_of(&self, events: &[ScriptEventKind]) -> bool {
    self.hooks.scripts.has_handlers_of(events, &self.world.stores.scripts)
  }
}
