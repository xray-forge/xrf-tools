use xrf_error::XrfResult;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord};

use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_definitions::ExplosionDefinitions;
use crate::projectile::projectile::Projectile;
use crate::projectile::projectile_context::ProjectileContext;
use crate::projectile::projectile_definition::ProjectileDefinition;
use crate::projectile::projectile_flight::ProjectileFlight;
use crate::projectile::projectile_motion::ProjectileMotion;
use crate::projectile::projectile_outcome::ProjectileOutcome;
use crate::projectile::projectile_step::ProjectileStep;

/// Projectiles in flight, in place of X-Ray's missiles and rockets (`CMissile`, `CCustomRocket`).
///
/// The step comes before that of the explosions, so a projectile's explosion goes off in the tick that ends it.
#[derive(Clone, Copy, Debug)]
pub struct Projectiles;

impl Projectiles {
  /// Flies every projectile of the context through the tick of `time`, in id order, and ends those whose fuse is up,
  /// those that hit what ends them and those a blast set off.
  ///
  /// An ended one queues the explosion of its entity, if it has one, where it is. One that left the level explodes
  /// nowhere.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world cannot sweep a projectile's ball.
  pub fn step(time: &LoopTime, context: &mut ProjectileContext<'_>) -> XrfResult<ProjectileStep> {
    let mut step: ProjectileStep = ProjectileStep::default();
    let flying: Vec<(ObjectId, Projectile)> = context
      .projectiles
      .iter()
      .map(|(id, projectile)| (id, *projectile))
      .collect();

    for (id, projectile) in flying {
      // One held by something flies no more.
      let Some(record) = context
        .objects
        .get_records()
        .get(id)
        .filter(|_| context.objects.get_parent(id).is_none())
      else {
        context.projectiles.remove(id);

        continue;
      };
      let Some(definition): Option<&ProjectileDefinition> = context.definitions.get(&record.entity) else {
        log::warn!("The entity {} is no projectile, so {id} is dropped", record.entity);
        context.projectiles.remove(id);
        step.ended.push(id);

        continue;
      };
      let mut flight: ProjectileFlight<'_> = ProjectileFlight {
        definition,
        physics: context.physics,
        targets: context.targets,
        projectile,
        motion: ProjectileMotion {
          position: record.position,
          direction: record.direction,
        },
      };
      let is_due: bool = projectile.is_set_off
        || projectile
          .find_fuse_left(definition, time)
          .is_some_and(|left| left.is_zero());
      let outcome: ProjectileOutcome = if is_due {
        ProjectileOutcome::Ended
      } else if projectile.is_resting && flight.is_supported()? {
        continue;
      } else {
        flight.fly(time)?
      };

      if outcome == ProjectileOutcome::Flying {
        let flown: Projectile = flight.projectile;

        context
          .projectiles
          .update_if_changed(id, time.tick, |projectile| *projectile = flown);
        step.moved.push((id, flight.motion));

        continue;
      }

      if outcome == ProjectileOutcome::Ended {
        Self::explode(record, &flight, context.exploding, context.explosions);
      }

      context.projectiles.remove(id);
      step.ended.push(id);
    }

    Ok(step)
  }

  /// Marks `projectile` to go off at its next step, credited to `owner`, when a blast's hit of `power` is enough for
  /// its `definition`. Returns whether it was.
  pub fn detonate(projectile: &mut Projectile, definition: &ProjectileDefinition, power: f32, owner: ObjectId) -> bool {
    let is_enough: bool = definition.detonation_power.is_some_and(|least| power >= least);

    if is_enough && !projectile.is_set_off {
      projectile.is_set_off = true;
      projectile.owner = owner;
    }

    is_enough
  }

  /// Queues the explosion of the object of `record` where `flight` ended, if its entity explodes.
  fn explode(
    record: &ObjectRecord,
    flight: &ProjectileFlight<'_>,
    exploding: &ExplosionDefinitions,
    explosions: &mut Vec<Explosion>,
  ) {
    if exploding.get(&record.entity).is_some() {
      explosions.push(Explosion {
        entity: record.entity.clone(),
        position: flight.motion.position,
        owner: flight.projectile.owner,
      });
    }
  }
}
