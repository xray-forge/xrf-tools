use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_ballistics::{
  BlastTarget, Projectile, ProjectileContext, ProjectileDefinition, ProjectileStep, Projectiles,
};
use xrf_game_contract::Hit;
use xrf_game_loop::LoopTime;
use xrf_game_movement::{MovementCamera, Mover};
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry, ObjectRelease};
use xrf_math::glam::Vec3;

use crate::body::creature_poser::CreaturePoser;
use crate::hit::game_bullet_targets::GameBulletTargets;
use crate::state::game_projectile::GameProjectile;
use crate::state::game_projectile_stage::GameProjectileStage;
use crate::state::game_state::GameState;
use crate::state::game_static_data::GameStaticData;
use crate::state::game_stores::GameStores;
use crate::state::game_throw_command::GameThrowCommand;
use crate::state::game_throw_error::GameThrowError;

impl GameState {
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
    let definition: &ProjectileDefinition = self
      .static_data
      .projectiles
      .get(entity)
      .ok_or_else(|| GameThrowError::NoProjectile { entity: entity.clone() })?;

    if !(0.0..=GameThrowCommand::MAX_SPEED).contains(speed) {
      return Err(GameThrowError::BadSpeed { speed: *speed });
    }

    let owner: ObjectId = self.world.player;
    let eye: MovementCamera = *self.get_player_body().ok_or(GameThrowError::NoPlayer)?.get_camera();
    let standing: ObjectPlace = self.world.objects.get_place(owner).ok_or(GameThrowError::NoPlayer)?;
    let forward: Vec3 = eye.get_forward().normalize_or(Vec3::Z);
    let carried: Vec3 = self.get_player_mover().map_or(Vec3::ZERO, Mover::get_velocity);
    let velocity: Vec3 = forward * *speed + carried;
    let place: ObjectPlace = ObjectPlace {
      position: eye.position,
      direction: if definition.is_facing_flight {
        ObjectPlace::get_pitched_facing(velocity.try_normalize().unwrap_or(forward))
      } else {
        ObjectPlace::get_facing(forward)
      },
      ..standing
    };
    let tick: u64 = self.progress.time.get_tick();
    let id: ObjectId = self
      .world
      .objects
      .create_in_level(entity, place)
      .ok_or(GameThrowError::NoFreeId)?;

    // An item's definition names the visual that the projectile is drawn with.
    self.static_data.items.fill_made(&mut self.world.objects, id);
    self.world.objects.bring_online(id, tick);
    self
      .world
      .stores
      .projectiles
      .insert(id, Projectile::new(owner, velocity, tick), tick);

    Ok(())
  }

  /// Returns projectile `id` at `time` as the tools show it; `None` for an object that is no projectile in flight.
  pub fn find_projectile(&self, id: ObjectId, time: &LoopTime) -> Option<GameProjectile> {
    let projectile: &Projectile = self.world.stores.projectiles.get(id)?;
    let definition: &ProjectileDefinition = self.static_data.projectiles.get(self.world.objects.get_entity(id)?)?;
    let burn_left: Option<Duration> = projectile.find_burn_left(definition, time);

    Some(GameProjectile {
      id,
      owner: projectile.owner,
      position: self.world.objects.get_place(id)?.position,
      velocity: projectile.velocity,
      stage: if projectile.is_resting {
        GameProjectileStage::Resting
      } else if burn_left.is_some_and(|left| !left.is_zero()) {
        GameProjectileStage::Burning
      } else {
        GameProjectileStage::Flying
      },
      fuse_left: projectile.find_fuse_left(definition, time),
      is_ended_by_contact: definition.fuse.on_contact,
      burn_left,
      detonation_power: definition.detonation_power,
    })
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
