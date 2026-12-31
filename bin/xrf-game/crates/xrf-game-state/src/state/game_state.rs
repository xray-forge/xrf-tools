use std::borrow::Cow;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_ballistics::{BulletHit, BulletSource, BulletTarget};
use xrf_game_body::CreatureBody;
use xrf_game_collision::CreatureShape;
use xrf_game_contract::{DamageTypeId, DamageTypeKind, Hit, MovementHeading, ViewState};
use xrf_game_definition::DefinitionReference;
use xrf_game_effects::{Effects, EffectsContext};
use xrf_game_graph::{GraphVertex, GraphVertexId, LevelId, WorldGraph};
use xrf_game_inventory::{InventoryMut, ItemAppearance};
use xrf_game_loop::{LoopOutcome, LoopSpan, LoopState, LoopSystem, LoopTime};
use xrf_game_movement::{
  CharacterBody, Knockdowns, Movement, MovementCamera, MovementCrash, MovementError, MovementEvent, MovementMode,
  Mover, WalkState,
};
use xrf_game_navigation::{PatrolCommandContext, PatrolRoutes};
use xrf_game_objects::{
  ObjectId, ObjectLifecycle, ObjectMagazine, ObjectPlace, ObjectRecord, ObjectRegistry, TeleportCause,
};
use xrf_game_script::{LogicTimers, LogicTrace, ScriptCallbacks};
use xrf_game_sound::{MaterialContact, MaterialContactKind};
use xrf_game_weapons::{
  ActiveSight, AmmoDefinition, WeaponConfig, WeaponConfigKey, WeaponConfigs, WeaponHand, WeaponHandThrow, WeaponHolder,
  WeaponState, WeaponThrowCharge, Weapons,
};
use xrf_game_world::GameWorld;
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::Vec3;

use crate::difficulty::difficulty_values::DifficultyValues;
use crate::phase::act_system::ActSystem;
use crate::phase::game_channels::GameChannels;
use crate::phase::resolve_system::ResolveSystem;
use crate::phase::simulate_system::SimulateSystem;
use crate::phase::think_system::ThinkSystem;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::spawn::game_placements::GamePlacements;
use crate::state::game_caches::GameCaches;
use crate::state::game_command::GameCommand;
use crate::state::game_command_kind::GameCommandKind;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_hand_frame::GameHandFrame;
use crate::state::game_holder_inventory::GameHolderInventory;
use crate::state::game_pose::GamePose;
use crate::state::game_progress::GameProgress;
use crate::state::game_rules::GameRules;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_system::GameSystem;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_entry::GameLevelEntry;
use crate::state::level::game_level_error::GameLevelError;
use crate::state::level::game_level_state::GameLevelState;

/// Root of the game systems the loop steps. It routes each command to its system, steps the systems in fixed phases,
/// and builds each system's context from its fields.
///
/// Data lives for the game (`world`, `progress`, `rules`, `difficulty`, `static_data`, `caches`, the movement layers,
/// `hooks`, `script_callbacks`), for the played level (`level`) or for one tick (`channels`).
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
  /// Functions scripts set on objects; the world's script stores save only their kinds.
  pub(crate) script_callbacks: ScriptCallbacks,
  /// Ticks at which time next wakes rules and state machines, which follow from the definitions and the states.
  pub(crate) logic_timers: LogicTimers,
  /// Record of what the world's rules and state machines did lately, for tools; nothing in play reads it.
  pub logic_trace: LogicTrace,
  /// Threads that step falls in parallel; `None` steps them on the loop's thread, with the same result.
  pub(crate) pool: Option<Arc<ThreadPool>>,
}

impl GameState {
  /// Heading of the player on entering a level: zero angles, as in X-Ray's `jump_to_level`. A presented game turns its
  /// control rotation to it, because no mouse input does.
  pub const ARRIVAL_HEADING: MovementHeading = MovementHeading { yaw: 0.0, pitch: 0.0 };

  /// Returns the player's mover, if it has one.
  pub fn get_player_mover(&self) -> Option<&Mover> {
    self.world.stores.movers.get(self.world.player)
  }

  /// Returns the player's body and eye, if it has one.
  pub fn get_player_body(&self) -> Option<&CharacterBody> {
    self.world.stores.character_bodies.get(self.world.player)
  }

  /// Returns the heading of the player's intent, or the default without an intent.
  pub fn get_player_heading(&self) -> MovementHeading {
    self
      .world
      .stores
      .intents
      .get(self.world.player)
      .map_or_else(MovementHeading::default, |intent| intent.heading)
  }

  /// Returns the game vertex a jump to another level departs from: the player's own, or else the nearest on its level.
  /// `None` while the player is off the graph.
  pub(crate) fn find_departure(&self) -> Option<GraphVertexId> {
    let place: ObjectPlace = self.world.objects.get_place(self.world.player)?;

    place.game_vertex.or_else(|| {
      self
        .static_data
        .graph
        .find_nearest_on_level(place.level?, place.position)
    })
  }

  /// Enters the level of `entry` and places the player where X-Ray's `jump_to_level` does.
  ///
  /// The player stands at the level point of the vertex `WorldGraph::find_level_arrival` finds from its present one,
  /// facing `ARRIVAL_HEADING`. The caches switch to the entry's visuals. Only the player and what it holds stay online
  /// until A-Life's sweep in the same step. Objects that exist only on the left level are released, and those of
  /// the entered one placed.
  ///
  /// # Errors
  ///
  /// Returns an error and keeps the played level when either level is not on the graph or the graph finds no arrival.
  fn enter_level(&mut self, entry: GameLevelEntry) -> Result<(), GameLevelError> {
    let GameLevelEntry { mut level, visuals } = entry;
    let name: String = level.name.clone();
    let target: LevelId = level
      .graph_level
      .ok_or_else(|| GameLevelError::LevelOffGraph { level: name.clone() })?;
    let graph: &WorldGraph = &self.static_data.graph;
    let departure: GraphVertexId = self.find_departure().ok_or(GameLevelError::PlayerOffGraph)?;
    let (arrival, vertex): (GraphVertexId, &GraphVertex) = graph
      .find_level_arrival(departure, target)
      .and_then(|arrival| Some((arrival, graph.get_vertex(arrival)?)))
      .ok_or(GameLevelError::ArrivalNotFound { level: name.clone() })?;
    let place: ObjectPlace = ObjectPlace {
      position: vertex.level_point,
      direction: Vec3::ZERO,
      level: Some(target),
      game_vertex: Some(arrival),
    };

    log::info!(
      "Game moves to level '{name}', {} ms of game time in",
      self.progress.time.get_elapsed()
    );

    level.entered = self.level.entered + 1;
    self.level = level;
    self.caches.enter_level(visuals);
    // All other objects go offline here, because the sweep checks only the entered level.
    self.world.objects.take_offline_except(self.world.player);
    self.world.objects.release_level_objects();

    let placed: GamePlacements = self.level.contents.place(&self.static_data.graph);

    self
      .static_data
      .entities
      .place_level_objects(&mut self.world.objects, &placed);
    self.caches.custom_data_mut().enter_level(&placed.placements);
    self.world.stores.enter_level();
    self.reset_view();

    let tick: u64 = self.progress.time.get_tick();
    let player: ObjectId = self.world.player;

    let GameStores {
      movers,
      character_bodies,
      knockdowns,
      ..
    } = &mut self.world.stores;

    if let Some(mut mover) = movers.get_mut(player, tick) {
      Knockdowns::end(knockdowns, &mut mover, player);
    }

    if let Some(mut body) = character_bodies.get_mut(player, tick) {
      body.enter_level(&self.static_data.movement, place.position, Self::ARRIVAL_HEADING);
    }

    if let Some(mut intent) = self.world.stores.intents.get_mut(player, tick) {
      intent.heading = Self::ARRIVAL_HEADING;
    }

    // A game without a record of its player faults at its next step, which must write it.
    self
      .world
      .objects
      .teleport_to(self.world.player, place, TeleportCause::LevelStart);

    Ok(())
  }

  /// Places the player's body at `camera`, resets the recoil turn of its view and sets its intent to the camera's
  /// heading.
  ///
  /// # Errors
  ///
  /// Returns an error and changes nothing when the body refuses the pose, such as a walker outside the physics world.
  fn apply_pose(&mut self, camera: MovementCamera) -> Result<(), MovementError> {
    let tick: u64 = self.progress.time.get_tick();
    let player: ObjectId = self.world.player;

    let GameStores {
      movers,
      character_bodies,
      knockdowns,
      ..
    } = &mut self.world.stores;

    if let (Some(mut mover), Some(mut body)) = (movers.get_mut(player, tick), character_bodies.get_mut(player, tick)) {
      let mode: MovementMode = match mover.get_mode() {
        MovementMode::Down => MovementMode::Walk,
        mode => mode,
      };

      body.stand(camera, mode, &self.static_data.movement)?;
      Knockdowns::end(knockdowns, &mut mover, player);
    }

    self.reset_view();

    if let Some(mut intent) = self.world.stores.intents.get_mut(player, tick) {
      intent.heading = camera.get_heading();
    }

    Ok(())
  }

  /// Toggles the player's mover between walking and flying.
  ///
  /// # Errors
  ///
  /// Returns an error and changes nothing when the mover refuses to walk, as outside the physics world.
  fn apply_noclip(&mut self) -> Result<(), MovementError> {
    let tick: u64 = self.progress.time.get_tick();

    let player: ObjectId = self.world.player;
    let GameStores {
      movers,
      character_bodies,
      knockdowns,
      ..
    } = &mut self.world.stores;

    if let (Some(mut mover), Some(body)) = (movers.get_mut(player, tick), character_bodies.get(player)) {
      Knockdowns::end(knockdowns, &mut mover, player);
      mover.toggle_mode(body, &self.static_data.movement)?;
    }

    Ok(())
  }

  /// Routes a world `command` to its system.
  fn apply_world(&mut self, command: GameWorldCommand) -> LoopOutcome<GameError> {
    match command {
      GameWorldCommand::Pose(camera) => match self.apply_pose(camera) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Movement(error)),
      },
      GameWorldCommand::Noclip => match self.apply_noclip() {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Movement(error)),
      },
      GameWorldCommand::Time(command) => self.progress.time.apply(command, ()).map_error(GameError::Time),
      GameWorldCommand::Patrol(command) => {
        let context: PatrolCommandContext<'_> = PatrolCommandContext {
          config: &self.static_data.navigation,
          patrols: &self.level.contents.patrols,
          stores: &mut self.world.stores.navigation,
          objects: &self.world.objects,
          player: self.world.player,
          tick: self.progress.time.get_tick(),
        };

        match PatrolRoutes::apply(command, context) {
          Ok(()) => LoopOutcome::Taken,
          Err(error) => LoopOutcome::Refused(GameError::Patrol(error)),
        }
      }
      GameWorldCommand::ReplaceLevel(entry) => match self.enter_level(*entry) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Level(error)),
      },
      GameWorldCommand::Spawn(command) => match self.spawn(&command) {
        Ok(_) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Spawn(error)),
      },
      GameWorldCommand::Attack(command) => match self.attack(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Attack(error)),
      },
      GameWorldCommand::Hit(command) => match self.hit(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Hit(error)),
      },
      GameWorldCommand::Explode(command) => match self.explode(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Explosion(error)),
      },
      GameWorldCommand::Throw(command) => match self.throw(&command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Throw(error)),
      },
      GameWorldCommand::Launch(command) => match self.launch(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Launch(error)),
      },
      GameWorldCommand::Knockdown(command) => match self.knock_down(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Launch(error)),
      },
      GameWorldCommand::Stagger(creature) => match self.stagger(creature) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Launch(error)),
      },
      GameWorldCommand::Give { owner, entity } => match self.give(owner, &entity) {
        Ok(()) => LoopOutcome::Taken,
        Err(refusal) => LoopOutcome::Refused(GameError::Inventory(refusal)),
      },
      GameWorldCommand::GiveLoadout(command) => match self.give_loadout(&command) {
        Ok(()) => LoopOutcome::Taken,
        Err(refusal) => LoopOutcome::Refused(GameError::Inventory(refusal)),
      },
      GameWorldCommand::ChangeEffects(command) => match self.change_effects(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Effect(error)),
      },
      GameWorldCommand::SetAttribute(command) => match self.set_attribute(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Effect(error)),
      },
      GameWorldCommand::ChangeDifficulty(command) => match self.change_difficulty(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Difficulty(error)),
      },
      GameWorldCommand::SetFact { fact, value } => {
        match self
          .progress
          .facts
          .set(&self.static_data.facts, &fact, value.as_deref())
        {
          Ok(()) => LoopOutcome::Taken,
          Err(error) => LoopOutcome::Refused(GameError::Fact(error)),
        }
      }
      GameWorldCommand::EnterState(command) => match self.enter_state(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::StateMachine(error)),
      },
      GameWorldCommand::EmitEvent(command) => match self.emit_event(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::EmitEvent(error)),
      },
    }
  }

  /// Resets the player's view to the presented heading, for a pose or a level change.
  pub(crate) fn reset_view(&mut self) {
    let tick: u64 = self.progress.time.get_tick();

    if let Some(mut view) = self.world.stores.views.get_mut(self.world.player, tick)
      && *view != ViewState::default()
    {
      *view = ViewState::default();
    }
  }

  /// Returns the material contact of the movement `event` of `mover`, which chooses its sound.
  pub(crate) fn get_contact(mover: ObjectId, event: &MovementEvent) -> MaterialContact {
    let (kind, feet, material): (MaterialContactKind, Vec3, Option<u16>) = match *event {
      MovementEvent::Step(step) => (
        MaterialContactKind::Step {
          power: step.pace.get_step_power(),
        },
        step.feet,
        Some(step.material),
      ),
      MovementEvent::Jump(jump) => (MaterialContactKind::Jump, jump.feet, jump.material),
      MovementEvent::Landing(landing) => (
        MaterialContactKind::Landing { speed: landing.speed },
        landing.feet,
        landing.material,
      ),
    };

    MaterialContact {
      object: mover,
      kind,
      material,
      feet,
    }
  }

  /// Returns the hit of a bullet on a body (`CBulletManager::DynamicObjectHit`), of its round's damage type and with
  /// the bone named by the creature's skeleton; `None` for a level face and a round without a type.
  pub(crate) fn find_creature_hit(&self, hit: &BulletHit) -> Option<Hit> {
    let target: BulletTarget = hit.target?;
    let ammo: Cow<'_, AmmoDefinition>;
    let damage_type: &DefinitionReference<DamageTypeKind> = match &hit.source {
      BulletSource::Round { ammo: entity, .. } => {
        ammo = self.static_data.weapons.get_ammo(entity);
        ammo.damage_type.as_ref()?
      }
      BulletSource::Fragment { entity } => &self.static_data.explosions.get(entity)?.fragments.as_ref()?.damage_type,
    };

    Some(Hit {
      target: target.object,
      owner: hit.owner,
      weapon: hit.source.get_weapon(),
      bone: self.find_bone_name(target),
      damage_type: self.find_damage_type(damage_type)?,
      power: hit.power,
      armor_piercing: hit.armor_piercing,
      direction: hit.direction,
      impulse: hit.impulse,
    })
  }

  /// Returns the name of the bone of `target` in its creature's skeleton.
  pub(crate) fn find_bone_name(&self, target: BulletTarget) -> Option<String> {
    let body: &CreatureBody = self.world.stores.bodies.get(target.object)?;

    body.model.get_bone_name(usize::from(target.bone)).map(String::from)
  }

  /// Returns the hit of a crash on `mover` itself, as the collision `SHit` in `CActor::UpdateCL`, without bone, weapon
  /// or armour piercing. Its damage type is the one that the mover's body names for the ground; `None` without one.
  pub(crate) fn find_crash_hit(&self, mover: ObjectId, crash: MovementCrash) -> Option<Hit> {
    let shape: &CreatureShape = self
      .static_data
      .creature_shapes
      .find(self.world.objects.get_entity(mover)?)?;
    let damage_type: &DefinitionReference<DamageTypeKind> = if crash.is_injurious {
      shape.injurious_crash_damage_type.as_ref()?
    } else {
      shape.crash_damage_type.as_ref()?
    };

    Some(Hit {
      target: mover,
      owner: mover,
      weapon: None,
      bone: None,
      damage_type: self.find_damage_type(damage_type)?,
      power: crash.power,
      armor_piercing: 0.0,
      direction: Vec3::ZERO,
      impulse: 0.0,
    })
  }

  /// Returns the damage type that a definition refers to. A load refuses a reference to an undeclared one.
  fn find_damage_type(&self, reference: &DefinitionReference<DamageTypeKind>) -> Option<DamageTypeId> {
    self.static_data.damage_types.get_names().find(reference.get_name())
  }

  /// Returns the player's drawn weapon for a frame, with the weapons system's clock and the player's dispersion;
  /// `None` without one.
  pub fn get_hand_frame(&self) -> Option<GameHandFrame> {
    let holder: &WeaponHolder = self.world.stores.weapons.holders.get(self.world.player)?;
    let hand: &WeaponHand = holder.hand.as_ref()?;

    let config: WeaponConfigKey = self.get_hand_config_key(hand);

    Some(GameHandFrame {
      hand: hand.clone(),
      appearance: self.find_hand_appearance(hand),
      now: self.world.stores.weapons.now,
      dispersion: holder.dispersion.current,
      sight: self.find_sight(hand, &config),
      throw_charge: self.find_throw_charge(hand, &config),
      config,
    })
  }

  /// Names the values of the attack that the firearm in `hand` is in.
  pub(crate) fn get_hand_config_key(&self, hand: &WeaponHand) -> WeaponConfigKey {
    let objects: &ObjectRegistry = &self.world.objects;

    Weapons::get_config_key(
      &self.static_data.weapons,
      hand,
      objects,
      &self.get_inventory().list_fitted(objects, hand.item),
    )
  }

  /// Returns what the model of the firearm in `hand` shows. While a reload loads it, the round is in the holder's
  /// hands, so the model shows it.
  fn find_hand_appearance(&self, hand: &WeaponHand) -> Option<Arc<ItemAppearance>> {
    let loading: Option<ObjectMagazine> = (hand.state == WeaponState::Reload).then(|| hand.get_magazine());

    self
      .get_inventory()
      .find_appearance_loading(&self.world.objects, hand.item, loading)
  }

  /// Returns the charge, from 0 to 1, of the throw that `hand` holds back; `None` when it holds none.
  fn find_throw_charge(&self, hand: &WeaponHand, key: &WeaponConfigKey) -> Option<f32> {
    let throw: WeaponHandThrow = hand.throw.filter(|throw| throw.is_held)?;
    let charge: WeaponThrowCharge = self.static_data.weapons.find(key)?.throw?.charge?;

    Some(charge.get_share(throw.speed))
  }

  /// Returns the sight of the firearm in `hand`, in the attack of `key`; `None` for one that has none.
  fn find_sight(&self, hand: &WeaponHand, key: &WeaponConfigKey) -> Option<ActiveSight> {
    let configs: &WeaponConfigs = &self.static_data.weapons;
    let config: &WeaponConfig = configs.find(key)?;
    let objects: &ObjectRegistry = &self.world.objects;
    let fitted: Vec<ObjectId> = hand
      .get_fitted_item()
      .map(|item| self.get_inventory().list_fitted(objects, item))
      .unwrap_or_default();
    let (item, sight) = Weapons::find_sight(configs, config, objects, &fitted)?;

    Some(ActiveSight {
      sight: *sight,
      item,
      magnification: sight.get_magnification(hand.zoom.get_steps_out(item)),
      raise_time: config.aim_hands_time,
    })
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
  fn apply(&mut self, command: GameCommand) -> LoopOutcome<GameError> {
    match command.kind {
      GameCommandKind::Control(command) => match self.apply_control(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(error),
      },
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
      GameSystem::Publish => self.step_publish(events),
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
          // A fact may name an object that is gone, as ids are never given out again.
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
      script_callbacks,
      // The next step clears the times of the state machines that end here.
      logic_timers: _,
      logic_trace,
      // The run's threads.
      pool: _,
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
    state_machines.forget(&lifecycle);
    logic_trace.forget(&lifecycle);
    stores.place_movers(objects, navigation_mesh.as_deref(), &lifecycle, time.get_tick());

    let mut inventory: InventoryMut<'_> = InventoryMut {
      config: &static_data.inventory,
      items: &static_data.items,
      stores: &mut stores.inventory,
      tick: time.get_tick(),
    };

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
    script_callbacks.forget(&lifecycle);
    transfers.extend_from_slice(lifecycle.get_transfers());
    life_changes.extend_from_slice(lifecycle.get_life_changes());
    time.apply_deferred(&lifecycle);

    self.drop_items(&lifecycle);
  }

  /// Returns whether A-Life has updated the played level and so brought the objects near the arrival online. This is
  /// false for a new game before its first step; after a level change A-Life updates in the same tick.
  fn has_begun(&self) -> bool {
    !self.world.stores.alife.is_update_due()
  }

  fn get_frame(&self) -> GameFrame {
    xrf_profiler::scope!("game frame");

    let objects: &ObjectRegistry = &self.world.objects;
    let still: CharacterBody = CharacterBody::default();
    let body: &CharacterBody = self.get_player_body().unwrap_or(&still);
    let mode: MovementMode = self.get_player_mover().map(Mover::get_mode).unwrap_or_default();
    let walk: &WalkState = body.get_walk();

    GameFrame {
      camera: *body.get_camera(),
      view: self
        .world
        .stores
        .views
        .get(self.world.player)
        .copied()
        .unwrap_or_default(),
      teleports: objects.get_teleports(self.world.player),
      held: self
        .world
        .stores
        .intents
        .get(self.world.player)
        .map(|intent| intent.input.get_keys())
        .unwrap_or_default(),
      feet: body.get_feet(),
      mode,
      stance: walk.stance,
      lean: walk.lean_roll,
      control: match mode {
        MovementMode::Walk => walk.control,
        MovementMode::Fly | MovementMode::NavWalk | MovementMode::Falling | MovementMode::Down => 0.0,
      },
      gait: walk.footing.map(|footing| footing.pace),
      is_limping: self.world.stores.health.limping.contains(self.world.player),
      // Reads only: a frame is presentation's copy and must change nothing.
      ground: walk
        .character
        .get()
        .and_then(|character| self.level.physics.get_character(character).ok())
        .map(|character| character.ground),
      time_of_day: self.progress.time.get_time_of_day(),
      elapsed: self.progress.time.get_elapsed(),
      elapsed_per_tick: self.progress.time.get_elapsed_per_tick(),
      time_factor: self.progress.time.get_clock().factor,
      poses: objects
        .get_online()
        .iter()
        .filter_map(|(id, _)| {
          let record: &ObjectRecord = objects.get_records().get(id)?;

          Some(GamePose {
            id,
            position: record.position,
            direction: record.direction,
            holder: objects.get_parent(id),
            teleports: objects.get_teleports(id),
            motion: self.world.stores.animation.motions.get(id).cloned(),
            bones: self.find_fallen_bones(id),
            visual: objects.get_visuals().get(id).map(|visual| Arc::clone(&visual.name)),
            // What is held is not drawn from its pose, but by who has it in hand.
            appearance: match objects.get_parent(id) {
              Some(_) => None,
              None => self.get_inventory().find_appearance(objects, id),
            },
            light: self.find_light(record),
            creature_type: self.find_creature_type(id),
            is_moving: self.world.stores.projectiles.contains(id) || self.world.stores.rigid_bodies.contains(id),
          })
        })
        .collect(),
      flights: self.list_flights(),
      level_entered: self.level.entered,
      graph_level: self.level.graph_level,
      player: self.world.player,
      hand: self.get_hand_frame(),
    }
  }
}
