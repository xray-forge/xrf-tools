use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_animation::{CreatureKind, CreatureMotions};
use xrf_game_ballistics::{BulletHit, BulletTarget};
use xrf_game_body::CreatureBodies;
use xrf_game_combat::{Hit, HitKind, ShotAim, ViewState};
use xrf_game_graph::{GameGraph, GameVertex, GameVertexId};
use xrf_game_inventory::Inventory;
use xrf_game_loop::{LoopOutcome, LoopSpan, LoopState, LoopSystem, LoopTime};
use xrf_game_movement::{
  Movement, MovementAction, MovementCamera, MovementCommand, MovementCrash, MovementEvent, MovementHeading,
  MovementMode, WalkStance, WalkState,
};
use xrf_game_navigation::{FormationSlots, Locomotion, Navigation, PatrolCommandContext, PatrolRoutes};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectWeapon};
use xrf_game_sound::{MaterialContact, MaterialContactKind, MaterialSounds};
use xrf_game_vitals::Stamina;
use xrf_game_weapons::{WeaponConfig, WeaponHand, WeaponHolder, WeaponShooter, Weapons};
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;

use crate::phase::act_system::ActSystem;
use crate::phase::game_channels::GameChannels;
use crate::phase::resolve_system::ResolveSystem;
use crate::phase::simulate_system::SimulateSystem;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::script::script_callbacks::ScriptCallbacks;
use crate::state::game_command::GameCommand;
use crate::state::game_error::GameError;
use crate::state::game_event::GameEvent;
use crate::state::game_frame::GameFrame;
use crate::state::game_level_entry::GameLevelEntry;
use crate::state::game_level_error::GameLevelError;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_pose::GamePose;
use crate::state::game_progress::GameProgress;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_system::GameSystem;
use crate::state::game_weapon_frame::GameWeaponFrame;

/// Composition root of the game systems that the loop steps: each command goes to its system, systems step in fixed
/// phases, and each gets its context from here rather than looking it up. Data lives for the game (`world`,
/// `progress`, `static_data`, `movement`, the movement layers, `hooks`, `script_callbacks`), for the played level
/// (`level`, replaced whole on a level change) or for one tick (`channels`). A new system adds its state, a command
/// route, its hooks' field in `ResolvedHooks`, a system of its phase with its step, its line in `apply_deferred` and
/// its line in `archive`.
#[derive(Debug)]
pub struct GameState {
  /// The registry, the player, the random streams and the per-object stores, lent to systems by part.
  pub world: GameWorld<GameStores>,
  pub progress: GameProgress,
  pub static_data: GameStaticData,
  pub level: GameLevelState,
  pub movement: Movement,
  /// The player's stamina, which movement spends and restores.
  pub stamina: Stamina,
  /// Where every owner's held items stand and what each holds in hand.
  pub inventory: Inventory,
  /// What the tick's phases hand later phases.
  pub channels: GameChannels,
  /// The sounds the player's steps, jumps and landings make on the materials they meet.
  pub material_sounds: MaterialSounds,
  /// Creatures' goal layer: patrol followers writing navigation's move requests.
  pub patrol_routes: PatrolRoutes,
  /// Creatures' goal layer for squads: followers in formation slots behind a walking commander.
  pub formation_slots: FormationSlots,
  /// Creatures' navigation layer, owning the move requests and their statuses.
  pub navigation: Navigation,
  /// Creatures' locomotion layer, owning the move targets.
  pub locomotion: Locomotion,
  /// The cycle each walking creature plays.
  pub creature_motions: CreatureMotions,
  /// Each online creature's body, the bone shapes bullets meet.
  pub bodies: CreatureBodies,
  pub hooks: ResolvedHooks,
  /// The functions scripts set on objects, beside what the world's script stores save of them.
  pub script_callbacks: ScriptCallbacks,
}

impl GameState {
  /// Channel emptying span in a step, as loop readouts name it.
  pub(crate) const INTAKE: LoopSpan = LoopSpan::new(0, "intake");

  /// Creature controllers span.
  pub(crate) const THINK: LoopSpan = LoopSpan::new(1, "think");

  /// Player movement span.
  pub(crate) const MOVEMENT: LoopSpan = LoopSpan::new(2, "movement");

  /// Holders' firearms span.
  pub(crate) const WEAPONS: LoopSpan = LoopSpan::new(3, "weapons");

  /// Bullet flight span.
  pub(crate) const BALLISTICS: LoopSpan = LoopSpan::new(4, "ballistics");

  /// Creature health span.
  pub(crate) const HEALTH: LoopSpan = LoopSpan::new(5, "health");

  /// Material sounds span.
  pub(crate) const SOUND: LoopSpan = LoopSpan::new(6, "sound");

  /// Patrol route followers span.
  pub(crate) const PATROL: LoopSpan = LoopSpan::new(7, "patrol");

  /// Formation slots span.
  pub(crate) const FORMATION: LoopSpan = LoopSpan::new(8, "formation");

  /// Navigation span.
  pub(crate) const NAVIGATION: LoopSpan = LoopSpan::new(9, "navigation");

  /// Locomotion span.
  pub(crate) const LOCOMOTION: LoopSpan = LoopSpan::new(10, "locomotion");

  /// Level physics step span.
  pub(crate) const PHYSICS: LoopSpan = LoopSpan::new(11, "physics step");

  /// Game time advance span.
  pub(crate) const TIME: LoopSpan = LoopSpan::new(12, "game time");

  /// A-Life switch, schedule and hooks span.
  pub(crate) const ALIFE: LoopSpan = LoopSpan::new(13, "alife");

  /// Creature motions span.
  pub(crate) const ANIMATION: LoopSpan = LoopSpan::new(14, "animation");

  /// Creature bodies span.
  pub(crate) const BODY: LoopSpan = LoopSpan::new(15, "body");

  /// Binder updates span.
  pub(crate) const SCRIPT_UPDATE: LoopSpan = LoopSpan::new(16, "script update");

  /// Channel hand-out span.
  pub(crate) const PUBLISH: LoopSpan = LoopSpan::new(17, "publish");

  /// Teleports the player record to the movement feet on the played graph level (`None` when the graph lacks it), so
  /// the registry level index and every actor position reader agree with the played level: on the level's game vertex
  /// nearest the feet and the AI map node under them, each `None` where the level has none. Returns `false`, teleporting
  /// nothing, when the game has no player record.
  pub(crate) fn teleport_player(&mut self) -> bool {
    let Some(standing) = self.world.objects.get_place(self.world.player) else {
      return false;
    };
    let feet: Vec3 = self.movement.get_feet();
    let level: Option<u8> = self.level.graph_level;

    self.world.objects.teleport_to(
      self.world.player,
      ObjectPlace {
        position: feet,
        direction: standing.direction,
        level,
        game_vertex: level
          .and_then(|level| self.patrol_routes.get_graph().find_nearest_on_level(level, feet))
          .map(|vertex| vertex.0),
        level_vertex: self
          .level
          .navigation_grid
          .as_ref()
          .and_then(|grid| grid.find_node(feet, standing.level_vertex)),
      },
    )
  }

  /// Enters `entry`'s level where xray16's `jump_to_level` arrives: on the vertex the game graph finds from the one the
  /// player stands on (`GameGraph::find_level_arrival`), standing at its level point, facing angles zero, on its game
  /// and level vertices. Refuses, keeping the played level, when the entered level or the player's has no graph level
  /// or the graph finds no arrival.
  fn enter_level(&mut self, entry: GameLevelEntry) -> Result<(), GameLevelError> {
    let GameLevelEntry { name, mut level } = entry;
    let target: u8 = level
      .graph_level
      .ok_or_else(|| GameLevelError::LevelOffGraph { level: name.clone() })?;
    let player: Option<ObjectPlace> = self.world.objects.get_place(self.world.player);
    let graph: &GameGraph = self.patrol_routes.get_graph();
    let departure: GameVertexId = player
      .and_then(|place| {
        place
          .game_vertex
          .map(GameVertexId)
          .or_else(|| graph.find_nearest_on_level(place.level?, place.position))
      })
      .ok_or(GameLevelError::PlayerOffGraph)?;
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
    self.world.stores.bullets.clear();
    self.reset_view();
    self.movement.enter_level(place.position, MovementHeading::default());
    // A game holding no record of its player faults at its next step, whose write needs it.
    self.world.objects.teleport_to(self.world.player, place);

    Ok(())
  }

  /// Turns the player's view back to the presented heading, as a pose or a level entered faces it anew.
  fn reset_view(&mut self) {
    let tick: u64 = self.progress.time.get_tick();

    if let Some(mut view) = self.world.stores.views.get_mut(self.world.player, tick)
      && *view != ViewState::default()
    {
      *view = ViewState::default();
    }
  }

  /// Returns the material contact `player`'s movement `event` makes, where its sound is chosen.
  pub(crate) fn get_contact(player: ObjectId, event: &MovementEvent) -> MaterialContact {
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
      object: player,
      kind,
      material,
      feet,
    }
  }

  /// How the player moves and aims as the weapons read it: walking at its speed along the ground, flying at none,
  /// crouched in either crouch, moving fast unless the slow-walk key is held or it leans, and aiming from the camera's
  /// eye along its view, as `CActor::g_fireParams` aims a first-person shot.
  pub(crate) fn get_shooter(&self) -> WeaponShooter {
    let walk: &WalkState = self.movement.get_walk();
    let is_walking: bool = self.movement.get_mode() == MovementMode::Walk;
    let camera: &MovementCamera = self.movement.get_camera();

    WeaponShooter {
      speed: if is_walking { walk.ground_velocity.length() } else { 0.0 },
      aim: ShotAim {
        origin: camera.position,
        direction: camera.get_forward().normalize_or(Vec3::Z),
      },
      is_crouched: is_walking && walk.stance != WalkStance::Standing,
      is_accelerated: !self.movement.get_input().is_held(MovementAction::Accel) && walk.lean.is_none(),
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
        .bodies
        .get(target.object)
        .and_then(|body| body.hit_boxes.get_bone_name(usize::from(target.bone)))
        .map(String::from),
      kind: HitKind::FireWound,
      power: hit.power,
      armor_piercing: hit.armor_piercing,
    })
  }

  /// The hit the player's crash strikes the player with, `CActor::UpdateCL`'s collision `SHit`: on no bone and no
  /// weapon, piercing nothing, a strike or on a burning material radiation.
  pub(crate) fn get_crash_hit(&self, crash: MovementCrash) -> Hit {
    Hit {
      target: self.world.player,
      owner: self.world.player,
      weapon: None,
      bone: None,
      kind: if crash.is_injurious {
        HitKind::Radiation
      } else {
        HitKind::Strike
      },
      power: crash.power,
      armor_piercing: 0.0,
    }
  }

  /// The player's drawn firearm as a frame shows it; `None` with no firearm drawn.
  fn get_weapon_frame(&self) -> Option<GameWeaponFrame> {
    let objects: &ObjectRegistry = &self.world.objects;
    let holder: &WeaponHolder = self.world.stores.weapons.holders.get(self.world.player)?;
    let hand: &WeaponHand = holder.hand.as_ref()?;
    let config: Option<&WeaponConfig> = self.static_data.weapons.get(&hand.section);
    let row: Option<&ObjectWeapon> = objects.get_weapons().get(hand.item);
    let ammo: Option<String> = config
      .zip(row)
      .and_then(|(config, row)| config.ammo_classes.get(usize::from(row.ammo_type)).cloned());
    let fire_mode: Option<i8> = config.filter(|config| !config.fire_modes.is_empty()).map(|config| {
      let mode: u8 = self
        .world
        .stores
        .weapons
        .items
        .get(hand.item)
        .map_or_else(|| config.get_start_fire_mode(), |item| item.fire_mode);

      config.get_queue_size(mode)
    });

    Some(GameWeaponFrame {
      hand: hand.clone(),
      now: self.world.stores.weapons.now,
      rounds: row.map_or(0, |row| row.rounds),
      magazine_size: config.map_or(0, |config| config.magazine_size),
      carried: ammo.as_deref().map_or(0, |section| {
        Weapons::count_carried(objects, &self.inventory, (self.world.player, section))
      }),
      ammo,
      fire_mode,
      dispersion: holder.dispersion.current,
      recoil: holder
        .recoil
        .filter(|recoil| recoil.weapon == hand.item)
        .map_or((0.0, 0.0), |recoil| (recoil.vertical, recoil.horizontal)),
    })
  }
}

impl LoopState for GameState {
  type Command = GameCommand;
  type Frame = GameFrame;
  type Event = GameEvent;
  type Error = GameError;

  type System = GameSystem;

  /// The channels emptied, then creatures' controllers decide; the player moves in the level physics and every holder's
  /// firearm acts; the bullets fired and those before fly and the health their hits took is resolved; then the sounds
  /// of movement, the creatures' layers from goal to place, physics bodies, game time and A-Life, which sees the player
  /// and creatures after this tick's moves, the creatures' motions, by every move of the tick and with those A-Life
  /// brought online, and the bodies of creatures come online; last the channels handed out as events.
  const SYSTEMS: &'static [(GameSystem, LoopSpan)] = &[
    (GameSystem::Intake, Self::INTAKE),
    (GameSystem::Think, Self::THINK),
    (GameSystem::Act(ActSystem::Movement), Self::MOVEMENT),
    (GameSystem::Act(ActSystem::Weapons), Self::WEAPONS),
    (GameSystem::Resolve(ResolveSystem::Ballistics), Self::BALLISTICS),
    (GameSystem::Resolve(ResolveSystem::Health), Self::HEALTH),
    (GameSystem::Simulate(SimulateSystem::Sound), Self::SOUND),
    (GameSystem::Simulate(SimulateSystem::Patrol), Self::PATROL),
    (GameSystem::Simulate(SimulateSystem::Formation), Self::FORMATION),
    (GameSystem::Simulate(SimulateSystem::Navigation), Self::NAVIGATION),
    (GameSystem::Simulate(SimulateSystem::Locomotion), Self::LOCOMOTION),
    (GameSystem::Simulate(SimulateSystem::Physics), Self::PHYSICS),
    (GameSystem::Simulate(SimulateSystem::Time), Self::TIME),
    (GameSystem::Simulate(SimulateSystem::Alife), Self::ALIFE),
    (GameSystem::Simulate(SimulateSystem::Animation), Self::ANIMATION),
    (GameSystem::Simulate(SimulateSystem::Body), Self::BODY),
    (GameSystem::ScriptUpdate, Self::SCRIPT_UPDATE),
    (GameSystem::Publish, Self::PUBLISH),
  ];

  /// Routes `command` to its system.
  fn apply(&mut self, command: GameCommand) -> LoopOutcome<GameError> {
    match command {
      GameCommand::Movement(command) => {
        if matches!(command, MovementCommand::SetCamera(_)) {
          self.reset_view();
        }

        self.movement.apply(command, ()).map_error(|never| match never {})
      }
      GameCommand::Time(command) => self.progress.time.apply(command, ()).map_error(GameError::Time),
      GameCommand::Patrol(command) => self
        .patrol_routes
        .apply(
          command,
          PatrolCommandContext {
            objects: &self.world.objects,
            player: self.world.player,
            navigation: &mut self.navigation,
            formation: &mut self.formation_slots,
          },
        )
        .map_error(GameError::Patrol),
      GameCommand::Inventory(command) => match self.apply_inventory(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(refusal) => LoopOutcome::Refused(GameError::Inventory(refusal)),
      },
      GameCommand::Weapon(command) => {
        let tick: u64 = self.progress.time.get_tick();

        // A player without a holder row has no hands to command.
        if let Some(mut holder) = self.world.stores.weapons.holders.get_mut(self.world.player, tick) {
          holder.requests.push(command);
        }

        LoopOutcome::Taken
      }
      GameCommand::ReplaceLevel(entry) => match self.enter_level(*entry) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Level(error)),
      },
      GameCommand::Spawn(command) => match self.spawn(&command) {
        Ok(_) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Spawn(error)),
      },
      GameCommand::Attack(command) => match self.attack(command) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Attack(error)),
      },
    }
  }

  /// Steps `system` in its phase, whose step builds each system's context from the state's fields.
  fn step_system(&mut self, system: GameSystem, time: &LoopTime, events: &mut Vec<GameEvent>) -> XrfResult<()> {
    match system {
      GameSystem::Intake => self.step_intake(),
      GameSystem::Think => self.step_think(time),
      GameSystem::Act(system) => self.step_act(system, time, events)?,
      GameSystem::Resolve(system) => self.step_resolve(system, time, events)?,
      GameSystem::Simulate(system) => self.step_simulate(system, time, events)?,
      GameSystem::ScriptUpdate => {
        xrf_profiler::scope!("script update");

        self.step_script_update(time.step, time.tick);
      }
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
      progress: GameProgress { time, alife },
      // Read from the tree by visual, keyed by no object.
      static_data: _,
      // The physics world holds the walking player alone, the graph level is a number and the navigation grid is the
      // level's ground, keyed by no object.
      level:
        GameLevelState {
          physics: _,
          graph_level: _,
          navigation_grid: _,
          ladders: _,
          entered: _,
        },
      movement,
      // The player's own numbers, keyed by no object.
      stamina: _,
      inventory,
      // Filled and handed out within a tick: the ids they carry are told as they were when written.
      channels: _,
      material_sounds,
      patrol_routes,
      formation_slots,
      navigation,
      locomotion,
      creature_motions,
      bodies,
      // Functions resolved at the start, keyed by no object.
      hooks: _,
      script_callbacks,
    } = self;

    movement.apply_deferred(&lifecycle);
    // Places of items gone or offline go first, then owners brought online place what they hold, as they take their
    // children on spawning.
    inventory.forget(&lifecycle);
    inventory.place_online(objects, &lifecycle);
    stores.forget(&lifecycle, time.get_tick());
    script_callbacks.forget(&lifecycle);
    material_sounds.apply_deferred(&lifecycle);
    patrol_routes.apply_deferred(&lifecycle);
    formation_slots.apply_deferred(&lifecycle);
    navigation.apply_deferred(&lifecycle);
    locomotion.apply_deferred(&lifecycle);
    time.apply_deferred(&lifecycle);
    alife.apply_deferred(&lifecycle);
    creature_motions.apply_deferred(&lifecycle);
    bodies.apply_deferred(&lifecycle);
  }

  fn get_frame(&self) -> GameFrame {
    xrf_profiler::scope!("game frame");

    let objects: &ObjectRegistry = &self.world.objects;
    let walk: &WalkState = self.movement.get_walk();

    GameFrame {
      camera: *self.movement.get_camera(),
      view: self
        .world
        .stores
        .views
        .get(self.world.player)
        .copied()
        .unwrap_or_default(),
      teleports: objects.get_teleports(self.world.player),
      held: *self.movement.get_input(),
      feet: self.movement.get_feet(),
      mode: self.movement.get_mode(),
      stance: walk.stance,
      lean: walk.lean_roll,
      control: match self.movement.get_mode() {
        MovementMode::Walk => walk.control,
        MovementMode::Fly => 0.0,
      },
      gait: walk.footing.map(|footing| footing.pace),
      // Read, never stepped: a frame is presentation's copy and changes nothing it reads.
      ground: walk
        .character
        .and_then(|character| self.level.physics.get_character(character).ok())
        .map(|character| character.ground),
      time_of_day: self.progress.time.get_time_of_day(),
      elapsed: self.progress.time.get_elapsed(),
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
            is_takeable: self
              .inventory
              .get_items()
              .get(&record.section)
              .is_some_and(|item| item.can_take),
            motion: self.creature_motions.get_motion(id).cloned(),
            visual: objects.get_visuals().get(id).map(|visual| Arc::clone(&visual.name)),
            kind: CreatureKind::of_class(&record.class),
          })
        })
        .collect(),
      level_entered: self.level.entered,
      graph_level: self.level.graph_level,
      player: self.world.player,
      active_item: self.inventory.get_active_item(objects, self.world.player),
      weapon: self.get_weapon_frame(),
    }
  }
}
