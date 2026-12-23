use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_ballistics::{BulletHit, BulletTarget};
use xrf_game_contract::{Hit, HitKind, MovementHeading, ViewState};
use xrf_game_graph::{GameGraph, GameVertex, GameVertexId};
use xrf_game_inventory::InventoryMut;
use xrf_game_loop::{LoopOutcome, LoopSpan, LoopState, LoopSystem, LoopTime};
use xrf_game_movement::{
  CharacterBody, Knockdowns, Movement, MovementCamera, MovementCrash, MovementError, MovementEvent, MovementMode,
  Mover, WalkState,
};
use xrf_game_navigation::{PatrolCommandContext, PatrolRoutes};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRecord, ObjectRegistry, TeleportCause};
use xrf_game_sound::{MaterialContact, MaterialContactKind};
use xrf_game_weapons::WeaponHolder;
use xrf_game_world::GameWorld;
use xrf_job::parallel::ThreadPool;
use xrf_math::glam::Vec3;

use crate::phase::act_system::ActSystem;
use crate::phase::game_channels::GameChannels;
use crate::phase::resolve_system::ResolveSystem;
use crate::phase::simulate_system::SimulateSystem;
use crate::phase::think_system::ThinkSystem;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::state::game_caches::GameCaches;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_hand_frame::GameHandFrame;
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

/// Composition root of the game systems that the loop steps: each command goes to its system, systems step in fixed
/// phases, and each gets its context from here rather than looking it up. Data lives for the game (`world`,
/// `progress`, `rules`, `static_data`, `caches`, the movement layers, `hooks`, `script_callbacks`), for the played
/// level (`level`, replaced whole on a level change) or for one tick (`channels`). A new system adds its
/// stores to `GameStores` with their line in its `forget`, a command route in `apply`, its hooks' field in
/// `ResolvedHooks`, a variant of its phase's system with its arm in that phase's step, its place in `SYSTEMS`, and its
/// name in `GameSystem::get_span`, its readout and its profiler zone; state outside the stores is also placed in
/// `apply_deferred` and `write_saved`, which name every field.
#[derive(Debug)]
pub struct GameState {
  /// The registry, the player, the random streams and the per-object stores, lent to systems by part.
  pub world: GameWorld<GameStores>,
  pub progress: GameProgress,
  /// The rules the game is played by, which systems read and no step writes: a world command or a load changes them.
  pub rules: GameRules,
  /// The configs read at the start, shared with the session's save context, which no step writes.
  pub static_data: Arc<GameStaticData>,
  /// What play reads from the tree as it first asks: a cold and a warm cache step alike.
  pub caches: GameCaches,
  pub level: GameLevelState,
  /// What the tick's phases hand later phases.
  pub(crate) channels: GameChannels,
  pub hooks: ResolvedHooks,
  /// The functions scripts set on objects, beside what the world's script stores save of them.
  pub(crate) script_callbacks: ScriptCallbacks,
  /// The threads falls step side by side on; `None` to step them on the loop's own, to the same end.
  pub(crate) pool: Option<Arc<ThreadPool>>,
}

impl GameState {
  /// Where the player faces on entering a level: angles zero, as xray16's `jump_to_level` arrives. A run showing the
  /// game turns its control rotation here as it shows the level, since no mouse turn tells it.
  pub const ARRIVAL_HEADING: MovementHeading = MovementHeading { yaw: 0.0, pitch: 0.0 };

  /// How the player moves; `None` for a game whose player has no mover.
  pub fn get_player_mover(&self) -> Option<&Mover> {
    self.world.stores.movers.get(self.world.player)
  }

  /// The player's body and its eye; `None` for a game whose player has none.
  pub fn get_player_body(&self) -> Option<&CharacterBody> {
    self.world.stores.character_bodies.get(self.world.player)
  }

  /// Where the player's controller faces it; ahead for a player without an intent.
  pub fn get_player_heading(&self) -> MovementHeading {
    self
      .world
      .stores
      .intents
      .get(self.world.player)
      .map_or_else(MovementHeading::default, |intent| intent.heading)
  }

  /// Teleports the player record to its body's feet on the played graph level (`None` when the graph lacks it), so
  /// the registry level index and every actor position reader agree with the played level: on the level's game vertex
  /// nearest the feet and the AI map node under them, each `None` where the level has none. Returns `false`,
  /// teleporting nothing, when the game has no player record or body.
  pub(crate) fn teleport_player(&mut self) -> bool {
    let (Some(standing), Some(body)) = (self.world.objects.get_place(self.world.player), self.get_player_body()) else {
      return false;
    };
    let feet: Vec3 = body.get_feet();
    let level: Option<u8> = self.level.graph_level;

    self.world.objects.teleport_to(
      self.world.player,
      ObjectPlace {
        position: feet,
        direction: standing.direction,
        level,
        game_vertex: level
          .and_then(|level| self.static_data.graph.find_nearest_on_level(level, feet))
          .map(|vertex| vertex.0),
        level_vertex: self
          .level
          .navigation_grid
          .as_ref()
          .and_then(|grid| grid.project_point(feet, None))
          .map(|ground| ground.level_vertex),
      },
      TeleportCause::LevelStart,
    )
  }

  /// Returns the game vertex a jump to another level departs from: the player's own, else the nearest on its level;
  /// `None` while the player stands off the graph.
  pub(crate) fn find_departure(&self) -> Option<GameVertexId> {
    let place: ObjectPlace = self.world.objects.get_place(self.world.player)?;

    place.game_vertex.map(GameVertexId).or_else(|| {
      self
        .static_data
        .graph
        .find_nearest_on_level(place.level?, place.position)
    })
  }

  /// Enters `entry`'s level where xray16's `jump_to_level` arrives: on the vertex the game graph finds from the one the
  /// player stands on (`GameGraph::find_level_arrival`), standing at its level point, facing `ARRIVAL_HEADING`, on its
  /// game and level vertices, the caches reading through its visuals, with nothing online but the player and what it
  /// holds until A-Life's sweep of the same step. Refuses, keeping the played level, when the entered level or the
  /// player's has no graph level or the graph finds no arrival.
  fn enter_level(&mut self, entry: GameLevelEntry) -> Result<(), GameLevelError> {
    let GameLevelEntry { mut level, visuals } = entry;
    let name: String = level.name.clone();
    let target: u8 = level
      .graph_level
      .ok_or_else(|| GameLevelError::LevelOffGraph { level: name.clone() })?;
    let graph: &GameGraph = &self.static_data.graph;
    let departure: GameVertexId = self.find_departure().ok_or(GameLevelError::PlayerOffGraph)?;
    let (arrival, vertex): (GameVertexId, &GameVertex) = graph
      .find_level_arrival(departure, target)
      .and_then(|arrival| Some((arrival, graph.get_vertex(arrival)?)))
      .ok_or(GameLevelError::ArrivalNotFound { level: name.clone() })?;
    let place: ObjectPlace = ObjectPlace {
      position: vertex.level_point,
      direction: Vec3::ZERO,
      level: Some(target),
      game_vertex: Some(arrival.0),
      level_vertex: Some(vertex.level_vertex),
    };

    log::info!(
      "Game moves to level '{name}' (graph level {target}), {} ms of game time in",
      self.progress.time.get_elapsed()
    );

    level.entered = self.level.entered + 1;
    self.level = level;
    self.caches.enter_level(visuals);
    // Nothing of the level left stays online: the sweep weighs the entered level alone and would never take it offline.
    self.world.objects.take_offline_except(self.world.player);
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

    // A game holding no record of its player faults at its next step, whose write needs it.
    self
      .world
      .objects
      .teleport_to(self.world.player, place, TeleportCause::LevelStart);

    Ok(())
  }

  /// Poses the player at `camera`: its body stands there, the view turns back to the presented heading and its intent
  /// faces where the camera faces.
  ///
  /// # Errors
  ///
  /// Refuses, changing nothing, a pose the body refuses: one standing a walker outside the physics world.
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
  /// Refuses, changing nothing, a walk the mover refuses: one outside the physics world.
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
          patrols: &self.static_data.patrols,
          graph: &self.static_data.graph,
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
      GameWorldCommand::Blast(command) => match self.blast(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Blast(error)),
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
      GameWorldCommand::Give { owner, section } => match self.give(owner, &section) {
        Ok(()) => LoopOutcome::Taken,
        Err(refusal) => LoopOutcome::Refused(GameError::Inventory(refusal)),
      },
      GameWorldCommand::SetDifficulty(difficulty) => {
        self.rules.difficulty = difficulty;

        LoopOutcome::Taken
      }
    }
  }

  /// Turns the player's view back to the presented heading, as a pose or a level entered faces it anew.
  pub(crate) fn reset_view(&mut self) {
    let tick: u64 = self.progress.time.get_tick();

    if let Some(mut view) = self.world.stores.views.get_mut(self.world.player, tick)
      && *view != ViewState::default()
    {
      *view = ViewState::default();
    }
  }

  /// Returns the material contact `mover`'s movement `event` makes, where its sound is chosen.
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

  /// The hit `hit` strikes the body it met with, a bullet's always a fire wound (`CBulletManager::DynamicObjectHit`),
  /// naming the bone by the creature's skeleton; `None` for a level face.
  pub(crate) fn get_creature_hit(&self, hit: &BulletHit) -> Option<Hit> {
    let target: BulletTarget = hit.target?;

    Some(Hit {
      target: target.object,
      owner: hit.owner,
      weapon: Some(hit.weapon),
      bone: self
        .world
        .stores
        .bodies
        .get(target.object)
        .and_then(|body| body.model.get_bone_name(usize::from(target.bone)))
        .map(String::from),
      kind: HitKind::FireWound,
      power: hit.power,
      armor_piercing: hit.armor_piercing,
      direction: hit.direction,
      impulse: hit.impulse,
    })
  }

  /// The hit `mover`'s crash strikes it with, `CActor::UpdateCL`'s collision `SHit`: on no bone and no weapon,
  /// piercing nothing, a strike or on a burning material radiation.
  pub(crate) fn get_crash_hit(mover: ObjectId, crash: MovementCrash) -> Hit {
    Hit {
      target: mover,
      owner: mover,
      weapon: None,
      bone: None,
      kind: if crash.is_injurious {
        HitKind::Radiation
      } else {
        HitKind::Strike
      },
      power: crash.power,
      armor_piercing: 0.0,
      direction: Vec3::ZERO,
      impulse: 0.0,
    }
  }

  /// The player's drawn firearm as a frame shows it, with the weapons system's clock and the player's dispersion;
  /// `None` with no firearm drawn.
  pub fn get_hand_frame(&self) -> Option<GameHandFrame> {
    let holder: &WeaponHolder = self.world.stores.weapons.holders.get(self.world.player)?;

    Some(GameHandFrame {
      hand: holder.hand.clone()?,
      now: self.world.stores.weapons.now,
      dispersion: holder.dispersion.current,
    })
  }
}

impl LoopState for GameState {
  type Command = GameCommand;
  type Frame = GameFrame;
  type Event = GameEvent;
  type Error = GameError;

  type System = GameSystem;

  /// The channels emptied, then creatures' controllers decide, patrols and formations first, then the ways they go by,
  /// one intent a creature last; creatures' use keys act on what they look at, online props and creatures stand as
  /// obstacles where the registry puts them, everyone moves, the player in the level physics and the rest on its AI
  /// map, and every holder's firearm acts; the bullets fired and those before fly and blasts go off, the health their
  /// hits took is resolved and the living thrown by them, the dead stalkers leave their loot, and stamina pays for the
  /// moves and hits; then the sounds of movement, physics bodies, game time and A-Life, which sees the player and
  /// creatures after this tick's moves, the visuals of objects near the player read ahead, the creatures' motions, by
  /// every move of the tick and with those A-Life brought online, and the bodies of creatures come online; then
  /// scripts' binders update, the last that may kill a creature, and those living remember who struck them and whom
  /// they heard; last the channels handed out as events. Their names are [`GameSystem::get_span`]'s.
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
    GameSystem::Act(ActSystem::Knockdowns),
    GameSystem::Act(ActSystem::Movement),
    GameSystem::Act(ActSystem::Weapons),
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
    GameSystem::ScriptUpdate,
    GameSystem::Perceive,
    GameSystem::Publish,
  ];

  fn get_span(system: GameSystem) -> LoopSpan {
    system.get_span()
  }

  /// Routes `command` to its creature's controller or its world system.
  fn apply(&mut self, command: GameCommand) -> LoopOutcome<GameError> {
    match command {
      GameCommand::Control(command) => match self.apply_control(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(error),
      },
      GameCommand::World(command) => self.apply_world(command),
    }
  }

  /// Steps `system` in its phase, whose step builds each system's context from the state's fields.
  fn step_system(&mut self, system: GameSystem, time: &LoopTime, events: &mut Vec<GameEvent>) -> XrfResult<()> {
    match system {
      GameSystem::Intake => self.step_intake(),
      GameSystem::Think(system) => self.step_think(system, time)?,
      GameSystem::Act(system) => self.step_act(system, time)?,
      GameSystem::Resolve(system) => self.step_resolve(system, time)?,
      GameSystem::Simulate(system) => self.step_simulate(system, time)?,
      GameSystem::ScriptUpdate => self.step_script_update(time.step, time.tick),
      GameSystem::Perceive => self.step_perceive(time),
      GameSystem::Publish => self.step_publish(events),
    }

    Ok(())
  }

  /// Takes what the registry's methods did to objects since the last hand-off and hands it to every system. Every field
  /// is named, so a new field does not build until it takes the lifecycle or is skipped with a reason.
  fn apply_deferred(&mut self) {
    let lifecycle: ObjectLifecycle = self.world.objects.take_lifecycle();

    if lifecycle.is_empty() {
      return;
    }

    let Self {
      world:
        GameWorld {
          // Wrote the lifecycle and keeps its own tables with it; the inventory reads it below.
          objects,
          // The player's id, which the registry never releases while the game runs.
          player: _,
          // Draws keyed by objects' ids, which keep no rows.
          random: _,
          stores,
        },
      progress: GameProgress { time },
      // Game-wide, keyed by no object.
      rules: _,
      // Read from the tree, keyed by no object; the inventory places by its configs below.
      static_data,
      // Read from the tree by visual, section or spawn id, keyed by no object.
      caches: _,
      // The physics world holds bodies' actors, which movement takes out below; obstacles follow the registry at the
      // next step; the graph level is a number and the navigation grid is the level's ground, keyed by no object.
      level:
        GameLevelState {
          name: _,
          physics,
          obstacles: _,
          graph_level: _,
          navigation_grid: _,
          crowd: _,
          identity: _,
          ladders: _,
          entered: _,
        },
      // Filled by the tick's commands and taken by its interact: the ids are resolved as they stand then.
      // Filled and handed out within a tick: the ids they carry are told as they were when written.
      channels: _,
      // Functions resolved at the start, keyed by no object.
      hooks: _,
      script_callbacks,
      // The run's threads.
      pool: _,
    } = self;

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

    // Places of items gone or offline go with the stores' rows first, then owners brought online place what they hold,
    // as they take their children on spawning.
    stores.forget(&lifecycle, time.get_tick());
    stores.place_movers(objects, &lifecycle, time.get_tick());
    InventoryMut {
      config: &static_data.inventory,
      items: &static_data.items,
      stores: &mut stores.inventory,
      tick: time.get_tick(),
    }
    .place_online(objects, &lifecycle);
    script_callbacks.forget(&lifecycle);
    time.apply_deferred(&lifecycle);
  }

  /// Returns whether A-Life has updated the played level, which puts what stands near the arrival online; a new game
  /// has not before its first step. A travel enters its level by a command, which A-Life follows in the same tick.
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
      // Read, never stepped: a frame is presentation's copy and changes nothing it reads.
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
            class: record.class.clone(),
          })
        })
        .collect(),
      level_entered: self.level.entered,
      graph_level: self.level.graph_level,
      player: self.world.player,
      hand: self.get_hand_frame(),
    }
  }
}
