use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_alife::{AlifeContext, AlifeEvent};
use xrf_game_animation::{CreatureKind, CreatureMotions, CreatureMotionsContext};
use xrf_game_ballistics::{Ballistics, BallisticsContext, BulletHit, BulletTarget};
use xrf_game_body::{CreatureBodies, CreatureBodiesContext};
use xrf_game_combat::{Hit, HitKind, Shot, ShotAim};
use xrf_game_graph::{GameGraph, GameVertex, GameVertexId};
use xrf_game_health::{CreatureDamage, Health, HealthContext};
use xrf_game_hooks::HookRegistry;
use xrf_game_inventory::Inventory;
use xrf_game_loop::{LoopOutcome, LoopSpan, LoopState, LoopSystem, LoopTime};
use xrf_game_movement::{
  Movement, MovementAction, MovementCamera, MovementContext, MovementCrash, MovementEvent, MovementHeading,
  MovementMode, WalkStance, WalkState,
};
use xrf_game_navigation::{
  FormationContext, FormationSlots, Locomotion, LocomotionContext, Navigation, NavigationContext, PatrolCommandContext,
  PatrolContext, PatrolRoutes,
};
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectWeapon};
use xrf_game_sound::{MaterialContact, MaterialContactKind, MaterialSounds, MaterialSoundsContext, SoundCue};
use xrf_game_vitals::Stamina;
use xrf_game_weapons::{ViewKick, WeaponConfig, WeaponEvent, WeaponHand, WeaponShooter, Weapons, WeaponsContext};
use xrf_game_world::GameWorld;
use xrf_math::glam::Vec3;

use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::hit::game_creature_equipment::GameCreatureEquipment;
use crate::hit::game_health_visuals::GameHealthVisuals;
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
use crate::state::game_system::GameSystem;
use crate::state::game_weapon_frame::GameWeaponFrame;

/// Composition root of the game systems that the loop steps: each command goes to its system, systems step in a fixed
/// order, and each gets its context from here rather than looking it up. Data lives for the game (`world`, `progress`,
/// `static_data`, `movement`, the movement layers, `hooks`) or for the played level (`level`, replaced whole on a level
/// change). A new system adds a field, a command route, its hook points at game start, a `GameSystem` with its step,
/// its line in `apply_deferred` and its line in `archive`.
#[derive(Debug)]
pub struct GameState {
  /// The registry, the player and the random streams, lent to systems by part.
  pub world: GameWorld,
  pub progress: GameProgress,
  pub static_data: GameStaticData,
  pub level: GameLevelState,
  pub movement: Movement,
  /// The player's stamina, which movement spends and restores.
  pub stamina: Stamina,
  /// Where every owner's held items stand and what each holds in hand.
  pub inventory: Inventory,
  /// The player's firearm in hand: its state, motion and queue, and each drawn firearm's mode and jam.
  pub weapons: Weapons,
  /// Bullets in flight through the played level.
  pub ballistics: Ballistics,
  /// Creatures' health as hits take it.
  pub health: Health,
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
  pub hooks: HookRegistry,
}

impl GameState {
  /// Player movement span in a step, as loop readouts name it.
  pub(crate) const MOVEMENT: LoopSpan = LoopSpan::new(0, "movement");

  /// Player firearm span.
  pub(crate) const WEAPONS: LoopSpan = LoopSpan::new(1, "weapons");

  /// Bullet flight span.
  pub(crate) const BALLISTICS: LoopSpan = LoopSpan::new(2, "ballistics");

  /// Creature health span.
  pub(crate) const HEALTH: LoopSpan = LoopSpan::new(3, "health");

  /// Material sounds span.
  pub(crate) const SOUND: LoopSpan = LoopSpan::new(4, "sound");

  /// Patrol route followers span.
  pub(crate) const PATROL: LoopSpan = LoopSpan::new(5, "patrol");

  /// Formation slots span.
  pub(crate) const FORMATION: LoopSpan = LoopSpan::new(6, "formation");

  /// Navigation span.
  pub(crate) const NAVIGATION: LoopSpan = LoopSpan::new(7, "navigation");

  /// Locomotion span.
  pub(crate) const LOCOMOTION: LoopSpan = LoopSpan::new(8, "locomotion");

  /// Level physics step span.
  pub(crate) const PHYSICS: LoopSpan = LoopSpan::new(9, "physics step");

  /// Game time advance span.
  pub(crate) const TIME: LoopSpan = LoopSpan::new(10, "game time");

  /// A-Life switch, schedule and hooks span.
  pub(crate) const ALIFE: LoopSpan = LoopSpan::new(11, "alife");

  /// Creature motions span.
  pub(crate) const ANIMATION: LoopSpan = LoopSpan::new(12, "animation");

  /// Creature bodies span.
  pub(crate) const BODY: LoopSpan = LoopSpan::new(13, "body");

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
    self.ballistics.clear();
    self.movement.enter_level(place.position, MovementHeading::default());
    // A game holding no record of its player faults at its next step, whose write needs it.
    self.world.objects.teleport_to(self.world.player, place);

    Ok(())
  }

  /// Returns the material contact `player`'s movement `event` makes, where its sound is chosen.
  fn get_contact(player: ObjectId, event: &MovementEvent) -> MaterialContact {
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
  fn get_shooter(&self) -> WeaponShooter {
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
  fn get_creature_hit(&self, hit: &BulletHit) -> Option<Hit> {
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
  fn get_crash_hit(&self, crash: MovementCrash) -> Hit {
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

  /// The drawn firearm as a frame shows it; `None` with no firearm drawn.
  fn get_weapon_frame(&self) -> Option<GameWeaponFrame> {
    let objects: &ObjectRegistry = &self.world.objects;
    let hand: &WeaponHand = self.weapons.get_hand()?;
    let config: Option<&WeaponConfig> = self.weapons.get_configs().get(&hand.section);
    let row: Option<&ObjectWeapon> = objects.get_weapons().get(hand.item);
    let ammo: Option<String> = config
      .zip(row)
      .and_then(|(config, row)| config.ammo_classes.get(usize::from(row.ammo_type)).cloned());
    let fire_mode: Option<i8> = config.filter(|config| !config.fire_modes.is_empty()).map(|config| {
      let mode: u8 = self
        .weapons
        .get_item(hand.item)
        .map_or_else(|| config.get_start_fire_mode(), |item| item.fire_mode);

      config.get_queue_size(mode)
    });

    Some(GameWeaponFrame {
      hand: hand.clone(),
      now: self.weapons.get_now(),
      rounds: row.map_or(0, |row| row.rounds),
      magazine_size: config.map_or(0, |config| config.magazine_size),
      carried: ammo.as_deref().map_or(0, |section| {
        Weapons::count_carried(objects, &self.inventory, (self.world.player, section))
      }),
      ammo,
      fire_mode,
      dispersion: self.weapons.get_dispersion().current,
      recoil: self
        .weapons
        .get_recoil()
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

  /// Movement in the level physics, the firearm in hand, the bullets it and those before fired, the health their hits
  /// took, and the sounds of movement, then the creatures' layers from goal to place, physics bodies, game time and
  /// A-Life, which sees the player and creatures after this tick's moves, then the creatures' motions, by every move
  /// of the tick and with those A-Life brought online, and last the bodies of creatures come online.
  const SYSTEMS: &'static [(GameSystem, LoopSpan)] = &[
    (GameSystem::Movement, Self::MOVEMENT),
    (GameSystem::Weapons, Self::WEAPONS),
    (GameSystem::Ballistics, Self::BALLISTICS),
    (GameSystem::Health, Self::HEALTH),
    (GameSystem::Sound, Self::SOUND),
    (GameSystem::Patrol, Self::PATROL),
    (GameSystem::Formation, Self::FORMATION),
    (GameSystem::Navigation, Self::NAVIGATION),
    (GameSystem::Locomotion, Self::LOCOMOTION),
    (GameSystem::Physics, Self::PHYSICS),
    (GameSystem::Time, Self::TIME),
    (GameSystem::Alife, Self::ALIFE),
    (GameSystem::Animation, Self::ANIMATION),
    (GameSystem::Body, Self::BODY),
  ];

  /// Routes `command` to its system.
  fn apply(&mut self, command: GameCommand) -> LoopOutcome<GameError> {
    match command {
      GameCommand::Movement(command) => self.movement.apply(command, ()).map_error(|never| match never {}),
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
      GameCommand::Weapon(command) => self.weapons.apply(command, ()).map_error(|never| match never {}),
      GameCommand::ReplaceLevel(entry) => match self.enter_level(*entry) {
        Ok(()) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Level(error)),
      },
      GameCommand::Spawn(command) => match self.spawn(&command) {
        Ok(_) => LoopOutcome::Taken,
        Err(error) => LoopOutcome::Refused(GameError::Spawn(error)),
      },
    }
  }

  /// Steps `system` with the context built from its fields. Events go to `events`, A-Life's after its own hooks heard
  /// them.
  fn step_system(&mut self, system: GameSystem, time: &LoopTime, events: &mut Vec<GameEvent>) -> XrfResult<()> {
    match system {
      GameSystem::Movement => {
        xrf_profiler::scope!("movement");

        let mut movement_events: Vec<MovementEvent> = Vec::new();

        self.stamina.set_load(self.get_player_load());
        self.movement.step(
          time,
          MovementContext {
            physics: &mut self.level.physics,
            ladders: &self.level.ladders,
            objects: &mut self.world.objects,
            player: self.world.player,
            stamina: &mut self.stamina,
            time_factor: self.progress.time.get_clock().factor,
            hooks: &self.hooks,
            events: &mut movement_events,
          },
        )?;
        events.extend(movement_events.into_iter().map(GameEvent::Movement));
      }
      GameSystem::Weapons => {
        xrf_profiler::scope!("weapons");

        let mut weapon_events: Vec<WeaponEvent> = Vec::new();
        let mut cues: Vec<SoundCue> = Vec::new();
        let mut shots: Vec<Shot> = Vec::new();
        let mut kicks: Vec<ViewKick> = Vec::new();
        let shooter: WeaponShooter = self.get_shooter();

        self.weapons.step(
          time,
          WeaponsContext {
            objects: &mut self.world.objects,
            random: &mut self.world.random,
            inventory: &mut self.inventory,
            player: self.world.player,
            shooter,
            hooks: &self.hooks,
            events: &mut weapon_events,
            cues: &mut cues,
            shots: &mut shots,
            kicks: &mut kicks,
          },
        )?;
        events.extend(weapon_events.into_iter().map(GameEvent::Weapon));
        events.extend(shots.into_iter().map(GameEvent::Shot));
        events.extend(kicks.into_iter().map(GameEvent::Kick));
        events.extend(cues.into_iter().map(GameEvent::Sound));
      }
      GameSystem::Ballistics => {
        xrf_profiler::scope!("ballistics");

        let shots: Vec<Shot> = events
          .iter()
          .filter_map(|event| match event {
            GameEvent::Shot(shot) => Some(shot.clone()),
            _ => None,
          })
          .collect();
        let mut hits: Vec<BulletHit> = Vec::new();

        self.ballistics.step(
          time,
          BallisticsContext {
            random: &mut self.world.random,
            shots: &shots,
            physics: &self.level.physics,
            targets: &GameBulletTargets {
              bodies: &self.bodies,
              hit_boxes: &self.static_data.hit_boxes,
              motions: &self.creature_motions,
              objects: &self.world.objects,
              time: *time,
            },
            hits: &mut hits,
          },
        )?;
        events.extend(hits.into_iter().map(GameEvent::Bullet));
      }
      GameSystem::Health => {
        xrf_profiler::scope!("health");

        let hits: Vec<Hit> = events
          .iter()
          .filter_map(|event| match event {
            GameEvent::Bullet(hit) => self.get_creature_hit(hit),
            GameEvent::Movement(MovementEvent::Landing(landing)) => {
              landing.crash.map(|crash| self.get_crash_hit(crash))
            }
            _ => None,
          })
          .collect();
        let mut damages: Vec<CreatureDamage> = Vec::new();

        self.health.step(
          time,
          HealthContext {
            hits: &hits,
            objects: &mut self.world.objects,
            equipment: &GameCreatureEquipment {
              inventory: &self.inventory,
            },
            hooks: &self.hooks,
            damages: &mut damages,
            random: &mut self.world.random,
            game_step: time.step.mul_f32(self.progress.time.get_clock().factor),
          },
        )?;
        events.extend(damages.into_iter().map(GameEvent::Damage));
      }
      GameSystem::Sound => {
        xrf_profiler::scope!("sound");

        let contacts: Vec<MaterialContact> = events
          .iter()
          .filter_map(|event| match event {
            GameEvent::Movement(event) => Some(Self::get_contact(self.world.player, event)),
            GameEvent::Weapon(_)
            | GameEvent::Shot(_)
            | GameEvent::Bullet(_)
            | GameEvent::Kick(_)
            | GameEvent::Damage(_)
            | GameEvent::Alife(_)
            | GameEvent::Sound(_) => None,
          })
          .collect();
        let mut cues: Vec<SoundCue> = Vec::new();

        self.material_sounds.step(
          time,
          MaterialSoundsContext {
            random: &mut self.world.random,
            contacts: &contacts,
            hooks: &self.hooks,
            cues: &mut cues,
          },
        )?;
        events.extend(cues.into_iter().map(GameEvent::Sound));
      }
      GameSystem::Patrol => {
        xrf_profiler::scope!("patrol");

        self.patrol_routes.step(
          time,
          PatrolContext {
            seed: self.world.random.get_seed(),
            navigation: &mut self.navigation,
          },
        )?;
      }
      GameSystem::Formation => {
        xrf_profiler::scope!("formation");

        self.formation_slots.step(
          time,
          FormationContext {
            objects: &self.world.objects,
            navigation: &mut self.navigation,
          },
        )?;
      }
      GameSystem::Navigation => {
        xrf_profiler::scope!("navigation");

        self.navigation.step(
          time,
          NavigationContext {
            objects: &self.world.objects,
            locomotion: &mut self.locomotion,
          },
        )?;
      }
      GameSystem::Locomotion => {
        xrf_profiler::scope!("locomotion");

        self.locomotion.step(
          time,
          LocomotionContext {
            objects: &mut self.world.objects,
            navigation_grid: self.level.navigation_grid.as_ref(),
          },
        )?;
      }
      GameSystem::Physics => {
        xrf_profiler::scope!("physics step");

        self.level.physics.step(time.step.as_secs_f32())?;
      }
      GameSystem::Time => {
        xrf_profiler::scope!("game time");

        self.progress.time.step(time, ())?;
      }
      GameSystem::Alife => {
        xrf_profiler::scope!("alife");

        let GameWorld { objects, player, .. } = &mut self.world;
        let actor: Vec3 = objects
          .get_records()
          .get(*player)
          .ok_or_else(|| XrfError::new_internal_error(format!("the game holds no record of its player {player}")))?
          .position;
        let mut alife_events: Vec<AlifeEvent> = Vec::new();

        self.progress.alife.step(
          time,
          AlifeContext {
            objects,
            hooks: &self.hooks,
            level: self.level.graph_level,
            actor,
            events: &mut alife_events,
          },
        )?;
        events.extend(alife_events.into_iter().map(GameEvent::Alife));
      }
      GameSystem::Animation => {
        xrf_profiler::scope!("animation");

        self.creature_motions.step(
          time,
          CreatureMotionsContext {
            objects: &self.world.objects,
            seed: self.world.random.get_seed(),
          },
        )?;
      }
      GameSystem::Body => {
        xrf_profiler::scope!("body");

        self.bodies.step(
          time,
          CreatureBodiesContext {
            objects: &self.world.objects,
            hit_boxes: &mut self.static_data.hit_boxes,
          },
        )?;

        if let Some(configs) = &self.static_data.configs {
          GameHealthVisuals { configs }.read_new((&self.bodies, time.tick), &mut self.health);
        }
      }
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
      weapons,
      ballistics,
      health,
      material_sounds,
      patrol_routes,
      formation_slots,
      navigation,
      locomotion,
      creature_motions,
      bodies,
      // Functions by name, keyed by no object.
      hooks: _,
    } = self;

    movement.apply_deferred(&lifecycle);
    // Places of items gone or offline go first, then owners brought online place what they hold, as they take their
    // children on spawning.
    inventory.forget(&lifecycle);
    inventory.place_online(objects, &lifecycle);
    weapons.apply_deferred(&lifecycle);
    ballistics.apply_deferred(&lifecycle);
    health.apply_deferred(&lifecycle);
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
