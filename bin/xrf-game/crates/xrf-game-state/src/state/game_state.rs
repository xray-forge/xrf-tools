use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_effects::{Effects, EffectsContext};
use xrf_game_inventory::InventoryMut;
use xrf_game_loop::{LoopSpan, LoopState, LoopTime};
use xrf_game_movement::Movement;
use xrf_game_objects::ObjectLifecycle;
use xrf_game_script::{HandlerTrace, LogicTimers, LogicTrace, StartedQuests};
use xrf_game_weapons::Weapons;
use xrf_game_world::GameWorld;
use xrf_job::parallel::ThreadPool;

use crate::difficulty::difficulty_values::DifficultyValues;
use crate::phase::act_system::ActSystem;
use crate::phase::game_channels::GameChannels;
use crate::phase::resolve_system::ResolveSystem;
use crate::phase::simulate_system::SimulateSystem;
use crate::phase::think_system::ThinkSystem;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::state::game_caches::GameCaches;
use crate::state::game_command::GameCommand;
use crate::state::game_command_kind::GameCommandKind;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_holder_inventory::GameHolderInventory;
use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_system::GameSystem;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_state::GameLevelState;

/// Root of the game systems the loop steps. It routes each command to its system, steps the systems in fixed phases,
/// and builds each system's context from its fields.
///
/// Data lives for the game (`world`, `progress`, `rules`, `difficulty`, `static_data`, `caches`, the movement layers,
/// `hooks`), for the played level (`level`) or for one tick (`channels`).
///
/// A new system adds its stores to `GameStores` and to its `forget`, a command route in `apply` and its hooks to
/// `ResolvedHooks`. It also adds a variant and a step arm to its phase, its place in `SYSTEMS` and its name in
/// `GameSystem::get_span`. State outside the stores is also listed in `apply_deferred` and `write_saved`, which name
/// every field.
#[derive(Debug)]
pub struct GameState {
  /// Registry, player, random streams and per-object stores.
  pub world: GameWorld<GameStores>,
  pub progress: GameProgress,
  /// Rules of the game. Only a world command or a load changes them, never a step.
  pub rules: GameRules,
  /// Values of the difficulties that the rules choose, joined again whenever they change.
  pub difficulty: DifficultyValues,
  /// Configs read at the start, shared with the session's save context; no step writes them.
  pub static_data: Arc<GameStaticData>,
  /// Data read from the tree on demand; cold and warm caches step alike.
  pub caches: GameCaches,
  pub level: GameLevelState,
  /// Results the tick's phases pass to later phases.
  pub(crate) channels: GameChannels,
  pub hooks: ResolvedHooks,
  /// Quests started with parameters as they read with their values, which follow from the definitions and the states.
  pub started_quests: StartedQuests,
  /// Times at which the clocks next wake rules and state machines, which follow from the definitions and the states.
  pub(crate) logic_timers: LogicTimers,
  /// Record of what the world's rules and state machines did lately, for tools; nothing in play reads it.
  pub logic_trace: LogicTrace,
  /// What became of the calls of the scripts' handlers, for tools alone.
  pub handler_trace: HandlerTrace,
  /// Threads that step falls in parallel; `None` steps them on the loop's thread, with the same result.
  pub(crate) pool: Option<Arc<ThreadPool>>,
}

impl GameState {
  /// Routes a world `command` to its system.
  fn apply_world(&mut self, command: GameWorldCommand) -> Result<(), GameError> {
    match command {
      GameWorldCommand::Pose(camera) => self.apply_pose(camera).map_err(GameError::Movement),
      GameWorldCommand::Noclip => self.apply_noclip().map_err(GameError::Movement),
      GameWorldCommand::Time(command) => self.progress.time.apply(command).map_err(GameError::Time),
      GameWorldCommand::ReplaceLevel(entry) => self.enter_level(*entry).map_err(GameError::Level),
      GameWorldCommand::RunAction(command) => self.run_action(&command).map_err(GameError::Action),
      GameWorldCommand::ChangeDifficulty(command) => self.change_difficulty(command).map_err(GameError::Difficulty),
    }
  }
}

impl LoopState for GameState {
  type Command = GameCommand;
  type Frame = GameFrame;
  type Event = GameEvent;
  type Error = GameError;

  type System = GameSystem;

  /// Systems in step order; `GameSystem` describes the phases and `GameSystem::get_span` names each system.
  ///
  /// Creatures decide first, then act: use keys before movement, movement before firing. Hits are resolved before the
  /// dead leave loot and before stamina pays for the tick's moves and hits.
  ///
  /// A-Life sees creatures after the tick's moves, and motions and bodies include the creatures it brought online.
  /// Script binders and then the world's rules run last of the systems that can kill, just before the survivors'
  /// memories.
  const SYSTEMS: &'static [GameSystem] = &[
    GameSystem::Intake,
    GameSystem::Think(ThinkSystem::Patrol),
    GameSystem::Think(ThinkSystem::Formation),
    GameSystem::Think(ThinkSystem::Crowd),
    GameSystem::Think(ThinkSystem::GiveWay),
    GameSystem::Think(ThinkSystem::Attack),
    GameSystem::Think(ThinkSystem::Decide),
    GameSystem::Think(ThinkSystem::Path),
    GameSystem::Think(ThinkSystem::Intent),
    GameSystem::Act(ActSystem::Interact),
    GameSystem::Act(ActSystem::Obstacles),
    GameSystem::Act(ActSystem::RigidBodies),
    GameSystem::Act(ActSystem::Knockdowns),
    GameSystem::Act(ActSystem::Movement),
    GameSystem::Act(ActSystem::Equip),
    GameSystem::Act(ActSystem::Weapons),
    GameSystem::Resolve(ResolveSystem::Projectiles),
    GameSystem::Resolve(ResolveSystem::Ballistics),
    GameSystem::Resolve(ResolveSystem::Effects),
    GameSystem::Resolve(ResolveSystem::Uses),
    GameSystem::Resolve(ResolveSystem::Health),
    GameSystem::Resolve(ResolveSystem::Knockback),
    GameSystem::Resolve(ResolveSystem::Stagger),
    GameSystem::Resolve(ResolveSystem::Death),
    GameSystem::Resolve(ResolveSystem::Vitals),
    GameSystem::Simulate(SimulateSystem::Sound),
    GameSystem::Simulate(SimulateSystem::Physics),
    GameSystem::Simulate(SimulateSystem::Time),
    GameSystem::Simulate(SimulateSystem::Alife),
    GameSystem::Simulate(SimulateSystem::ReadAhead),
    GameSystem::Simulate(SimulateSystem::Animation),
    GameSystem::Simulate(SimulateSystem::Body),
    GameSystem::Simulate(SimulateSystem::Volumes),
    GameSystem::ScriptUpdate,
    GameSystem::Logic,
    GameSystem::Perceive,
    GameSystem::Publish,
  ];

  fn get_span(system: GameSystem) -> LoopSpan {
    system.get_span()
  }

  /// Routes `command` to its creature's controller or to its world system.
  fn apply(&mut self, command: GameCommand) -> Result<(), GameError> {
    match command.kind {
      GameCommandKind::Control(command) => self.apply_control(command),
      GameCommandKind::World(command) => self.apply_world(command),
    }
  }

  /// Steps `system` in its phase, which builds the system's context from the state's fields.
  fn step_system(&mut self, system: GameSystem, time: &LoopTime, events: &mut Vec<GameEvent>) -> XrfResult<()> {
    match system {
      GameSystem::Intake => self.step_intake(),
      GameSystem::Think(system) => self.step_think(system, time)?,
      GameSystem::Act(system) => self.step_act(system, time)?,
      GameSystem::Resolve(system) => self.step_resolve(system, time)?,
      GameSystem::Simulate(system) => self.step_simulate(system, time)?,
      GameSystem::ScriptUpdate => self.step_script_update(time.step, time.tick),
      GameSystem::Logic => self.step_logic(time.step, time.tick),
      GameSystem::Perceive => self.step_perceive(time),
      GameSystem::Publish => self.step_publish(time, events),
    }

    Ok(())
  }

  /// Takes the registry's changes to objects since the last call and passes them to every system. Every field is named
  /// here, so a new field does not build until it is handled or skipped with a reason.
  fn apply_deferred(&mut self) {
    let lifecycle: ObjectLifecycle = self.world.objects.take_lifecycle();

    if lifecycle.is_empty() {
      return;
    }

    let Self {
      world:
        GameWorld {
          // It wrote the lifecycle and has updated its tables; the inventory reads it below.
          objects,
          // The registry never releases the player's id while the game runs.
          player: _,
          // Draws are keyed by object ids and keep no rows.
          random: _,
          stores,
        },
      progress:
        GameProgress {
          time,
          // The logic has them let go of what left the game, once it has heard of it.
          facts: _,
          // Game-wide, not keyed by objects.
          world_rules: _,
          state_machines,
          transfers,
          life_changes,
          // Heard with the ids as they were when emitted.
          emitted_events: _,
        },
      // Game-wide, not keyed by objects.
      rules: _,
      // Read from the tree, not keyed by objects; its entities complete the objects created, and the inventory below
      // places items by its configs.
      static_data,
      // Read from the tree by visual, entity or placement key, not keyed by objects. Its custom data names the objects
      // created.
      caches,
      // Movement removes the bodies' actors from the physics world below, and obstacles follow the registry at the next
      // step. The rest is not keyed by objects.
      level:
        GameLevelState {
          name: _,
          physics,
          obstacles: _,
          graph_level: _,
          navigation_mesh,
          crowd: _,
          identity: _,
          contents: _,
          // It looks each object up in the registry.
          volumes: _,
          entered: _,
        },
      // Filled and emptied within a tick; events keep the ids as they were when written. The effects below tell theirs.
      channels,
      // Functions resolved at the start, not keyed by objects.
      hooks: _,
      // The next step clears the quests and the times of the state machines that end here.
      started_quests: _,
      logic_timers: _,
      logic_trace,
      // The run's threads.
      pool: _,
      // Counts of handlers, which no object owns.
      handler_trace: _,
      // Of definitions, which name no object.
      difficulty: _,
    } = self;

    static_data.entities.fill_made(objects, lifecycle.get_created());
    caches
      .custom_data_mut()
      .give_story_ids(objects, lifecycle.get_created());

    if let Err(error) = Movement::forget(
      physics,
      objects,
      &mut stores.movers,
      &mut stores.character_bodies,
      &mut stores.knockdowns,
      &lifecycle,
    ) {
      log::error!("Bodies gone left their actors in the physics world: {error}");
    }

    Effects::forget(
      objects,
      &lifecycle,
      EffectsContext {
        definitions: &static_data.effects,
        registry: &static_data.attributes,
        active: &mut stores.effects,
        attributes: &mut stores.attributes,
        events: &mut channels.ended_effects,
        time: time.get_effect_time(&time.get_loop_time()),
      },
    );

    // Places of released items are removed with the stores' rows first; then those who held them are settled, and
    // owners brought online place what they were given while offline.
    stores.forget(&lifecycle, time.get_tick());
    state_machines.forget(&static_data.state_machines, &lifecycle);
    logic_trace.forget(&lifecycle);
    stores.place_movers(objects, navigation_mesh.as_deref(), &lifecycle, time.get_tick());

    let mut inventory: InventoryMut<'_> = static_data.get_inventory_mut(&mut stores.inventory, time.get_tick());

    inventory.settle_released(objects, &lifecycle);
    inventory.place_online(objects, &lifecycle);
    // What comes off a weapon has its place in the inventory by now, and its rounds go to a place beside it.
    Weapons::settle_transfers(
      &static_data.weapons,
      &mut stores.weapons.items,
      objects,
      &mut GameHolderInventory { inventory },
      &lifecycle,
      time.get_tick(),
    );
    transfers.extend_from_slice(lifecycle.get_transfers());
    life_changes.extend_from_slice(lifecycle.get_life_changes());

    self.drop_items(&lifecycle);
  }

  /// Returns whether A-Life has updated the played level and so brought the objects near the arrival online. This is
  /// false for a new game before its first step; after a level change A-Life updates in the same tick.
  fn has_begun(&self) -> bool {
    !self.world.stores.alife.is_update_due()
  }

  fn get_frame(&self) -> GameFrame {
    self.build_frame()
  }
}
