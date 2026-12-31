use xrf_error::XrfResult;
use xrf_game_ballistics::{
  BlastTarget, BulletTargets, Projectile, ProjectileContext, ProjectileDefinition, ProjectileStep, Projectiles,
};
use xrf_game_contract::{Hit, ProjectileLaunch, ShotAim};
use xrf_game_loop::LoopTime;
use xrf_game_movement::{MovementCamera, Mover};
use xrf_game_objects::{EntityName, ObjectId, ObjectPlace, ObjectRegistry, ObjectRelease, ObjectVisual};
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::state::game_flight::GameFlight;
use crate::state::game_projectile::GameProjectile;
use crate::state::game_projectile_stage::GameProjectileStage;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_throw_command::GameThrowCommand;
use crate::state::game_throw_error::GameThrowError;

impl GameState {
  /// Metres within which a weapon with drop compensation finds what it is aimed at, X-Ray's of `CWeaponRG6::FireStart`.
  const AIMED_RANGE: f32 = 300.0;

  /// Creates the projectile of `command` at the player's eye, flying from this tick on.
  ///
  /// It is an object like any other, so it has an id, is drawn and is saved. It exists only while its level is played.
  ///
  /// # Errors
  ///
  /// Returns an error, creating nothing, for an entity that is no projectile, for a speed below zero or past
  /// [`GameThrowCommand::MAX_SPEED`], and without a player or a free id.
  pub(crate) fn throw(&mut self, command: &GameThrowCommand) -> Result<(), GameThrowError> {
    let GameThrowCommand { entity, speed } = command;

    if self.static_data.projectiles.get(entity).is_none() {
      return Err(GameThrowError::NoProjectile { entity: entity.clone() });
    }

    if !(0.0..=GameThrowCommand::MAX_SPEED).contains(speed) {
      return Err(GameThrowError::BadSpeed { speed: *speed });
    }

    let owner: ObjectId = self.world.player;
    let eye: MovementCamera = *self.get_player_body().ok_or(GameThrowError::NoPlayer)?.get_camera();
    let standing: ObjectPlace = self.world.objects.get_place(owner).ok_or(GameThrowError::NoPlayer)?;
    let forward: Vec3 = eye.get_forward().normalize_or(Vec3::Z);
    let carried: Vec3 = self.get_player_mover().map_or(Vec3::ZERO, Mover::get_velocity);
    let place: ObjectPlace = ObjectPlace {
      position: eye.position,
      direction: ObjectPlace::get_facing(forward),
      ..standing
    };
    let projectile: Projectile = Projectile::new(owner, forward * *speed + carried, self.progress.time.get_tick());

    self
      .create_projectile(entity, place, projectile)
      .ok_or(GameThrowError::NoFreeId)?;

    Ok(())
  }

  /// Creates the projectiles that weapons launched, or creatures threw, this `tick`. They fly from it on.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's physics refuses the ray along which a weapon with drop compensation is aimed.
  pub(crate) fn launch_projectiles(&mut self, tick: u64) -> XrfResult<()> {
    let launches: Vec<ProjectileLaunch> = self.channels.launches.get().to_vec();

    for launch in launches {
      let (Some(definition), Some(standing)) = (
        self.static_data.projectiles.get(&launch.projectile),
        self.world.objects.get_place(launch.shooter),
      ) else {
        continue;
      };
      let forward: Vec3 = if launch.is_drop_compensated {
        self
          .find_aimed_offset(launch.shooter, launch.aim)?
          .and_then(|offset| definition.find_launch_direction(offset, launch.speed))
          .unwrap_or(launch.aim.direction)
      } else {
        launch.aim.direction
      };
      let place: ObjectPlace = ObjectPlace {
        position: launch.aim.origin,
        direction: ObjectPlace::get_facing(forward),
        ..standing
      };
      // The hand that throws moves with its creature.
      let carried: Vec3 = match launch.weapon {
        Some(_) => Vec3::ZERO,
        None => self
          .world
          .stores
          .movers
          .get(launch.shooter)
          .map_or(Vec3::ZERO, Mover::get_velocity),
      };
      let projectile: Projectile = Projectile {
        weapon: launch.weapon,
        ..Projectile::new(launch.shooter, forward * launch.speed + carried, tick)
      };

      if self.create_projectile(&launch.projectile, place, projectile).is_none() {
        log::warn!("No id is left for {} launched by {}", launch.projectile, launch.shooter);
      }
    }

    Ok(())
  }

  /// Returns the way along `aim` to the first level face or body it meets within [`Self::AIMED_RANGE`], the body of
  /// `shooter` aside; `None` without one.
  fn find_aimed_offset(&self, shooter: ObjectId, aim: ShotAim) -> XrfResult<Option<Vec3>> {
    let line: Vec3 = aim.direction * Self::AIMED_RANGE;
    let ground: Option<f32> = self.level.physics.cast_solid_ray(aim.origin, line)?;
    let distance: Option<f32> = self
      .lend_bodies()
      .cast_ray(aim.origin, line, Some(shooter))
      .into_iter()
      .map(|hit| hit.distance)
      .chain(ground)
      .min_by(f32::total_cmp);

    Ok(distance.map(|distance| aim.direction * distance))
  }

  /// Creates the object of `entity` at `place` that flies as `projectile`. Returns `None` for an entity that is no
  /// projectile, and without a free id.
  ///
  /// It is drawn as the entity's projectile says, or as its item looks. One that points along its flight is
  /// turned to it.
  fn create_projectile(&mut self, entity: &EntityName, place: ObjectPlace, projectile: Projectile) -> Option<ObjectId> {
    let definition: &ProjectileDefinition = self.static_data.projectiles.get(entity)?;
    let objects: &mut ObjectRegistry = &mut self.world.objects;
    let tick: u64 = projectile.thrown;
    let id: ObjectId = objects.create_in_level(
      entity,
      ObjectPlace {
        direction: if definition.is_facing_flight && projectile.velocity != Vec3::ZERO {
          ObjectPlace::get_pitched_facing(projectile.velocity)
        } else {
          place.direction
        },
        ..place
      },
    )?;

    self.static_data.items.fill_made(objects, id);

    if let Some(visual) = definition.visual.as_deref().and_then(ObjectVisual::of_name) {
      objects.set_visual(id, visual);
    }

    objects.bring_online(id, tick);
    self.world.stores.projectiles.insert(id, projectile, tick);

    Some(id)
  }

  /// Returns projectile `id` at `time` as the tools show it; `None` for an object that is no projectile in flight.
  pub fn find_projectile(&self, id: ObjectId, time: &LoopTime) -> Option<GameProjectile> {
    let projectile: &Projectile = self.world.stores.projectiles.get(id)?;
    let definition: &ProjectileDefinition = self.static_data.projectiles.get(self.world.objects.get_entity(id)?)?;

    Some(GameProjectile {
      id,
      owner: projectile.owner,
      weapon: projectile.weapon,
      position: self.world.objects.get_place(id)?.position,
      velocity: projectile.velocity,
      stage: if projectile.is_resting {
        GameProjectileStage::Resting
      } else if projectile.is_burning(definition, time) {
        GameProjectileStage::Burning
      } else {
        GameProjectileStage::Flying
      },
      fuse_left: projectile.find_fuse_left(definition, time),
      is_ended_by_contact: definition.fuse.on_contact,
      burn_left: projectile.find_burn_left(definition, time),
      detonation_power: definition.detonation_power,
    })
  }

  /// Returns the flight of every projectile that does not lie still after the last tick, in id order.
  pub(crate) fn list_flights(&self) -> Vec<GameFlight> {
    let time: LoopTime = self.progress.time.get_loop_time();

    self
      .world
      .stores
      .projectiles
      .iter()
      .filter(|(_, projectile)| !projectile.is_resting)
      .filter_map(|(id, projectile)| {
        let entity: &EntityName = self.world.objects.get_entity(id)?;
        let definition: &ProjectileDefinition = self.static_data.projectiles.get(entity)?;

        Some(GameFlight {
          id,
          entity: entity.clone(),
          weapon: projectile.weapon,
          thrown: projectile.thrown,
          is_burning: projectile.is_burning(definition, &time),
          velocity: projectile.velocity,
        })
      })
      .collect()
  }

  /// Flies the projectiles through the tick of `time`, moves their objects and releases those that ended.
  pub(crate) fn step_projectiles(&mut self, time: &LoopTime) -> XrfResult<()> {
    if self.world.stores.projectiles.is_empty() {
      return Ok(());
    }

    let step: ProjectileStep = Projectiles::step(
      time,
      &mut ProjectileContext {
        definitions: &self.static_data.projectiles,
        exploding: &self.static_data.explosions,
        projectiles: &mut self.world.stores.projectiles,
        objects: &self.world.objects,
        physics: &self.level.physics,
        targets: &GameBulletTargets {
          poser: CreaturePoser {
            bodies: &self.world.stores.bodies,
            motions: &self.world.stores.animation.motions,
            time: *time,
          },
          body_models: self.caches.get_body_models(),
          knockdowns: &self.world.stores.knockdowns,
          fallen_poses: self.caches.get_fallen_poses(),
          objects: &self.world.objects,
        },
        explosions: &mut self.world.stores.explosions,
      },
    )?;
    let objects: &mut ObjectRegistry = &mut self.world.objects;

    for (id, motion) in step.moved {
      if let Some(place) = objects.get_place(id) {
        objects.move_to(
          id,
          ObjectPlace {
            position: motion.position,
            direction: motion.direction,
            ..place
          },
        );
      }
    }

    for id in step.ended {
      let _: ObjectRelease = objects.release(id);
    }

    Ok(())
  }

  /// Returns the projectiles that a blast may set off, in id order, each as a body of its ball's size.
  pub(crate) fn find_projectile_blast_targets(&self) -> impl Iterator<Item = BlastTarget> {
    let objects: &ObjectRegistry = &self.world.objects;

    self.world.stores.projectiles.iter().filter_map(|(id, _)| {
      let definition: &ProjectileDefinition = self.static_data.projectiles.get(objects.get_entity(id)?)?;

      definition.detonation_power?;

      Some(BlastTarget {
        object: id,
        feet: objects.get_place(id)?.position - Vec3::Y * definition.radius,
        height: 2.0 * definition.radius,
        radius: definition.radius,
      })
    })
  }
}

impl GameStores {
  /// Takes the hits on projectiles out of the blasts' `hits` of `tick`, and has each projectile hit hard enough go off
  /// at its next step.
  pub(crate) fn detonate_projectiles(
    &mut self,
    static_data: &GameStaticData,
    objects: &ObjectRegistry,
    hits: &mut Vec<Hit>,
    tick: u64,
  ) {
    if self.projectiles.is_empty() {
      return;
    }

    hits.retain(|hit| {
      if !self.projectiles.contains(hit.target) {
        return true;
      }

      if let Some(definition) = objects
        .get_entity(hit.target)
        .and_then(|entity| static_data.projectiles.get(entity))
      {
        self.projectiles.update_if_changed(hit.target, tick, |projectile| {
          Projectiles::detonate(projectile, definition, hit.power, hit.owner)
        });
      }

      false
    });
  }
}
