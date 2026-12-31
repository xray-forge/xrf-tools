use xrf_error::XrfResult;
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::config::ballistics_config::BallisticsConfig;
use crate::config::bullet_materials::BulletMaterials;
use crate::flight::bullet::Bullet;
use crate::system::ballistics_context::BallisticsContext;
use crate::system::flight_context::FlightContext;

/// Bullets flown as `CBulletManager` flies them in single player.
///
/// Each pellet leaves dispersed about the aim and flies along its trajectory in straight traced lines at most 0.1 m
/// from the arc. At each face or bone shape it passes, ricochets, sticks or pierces by the material, and its trajectory
/// starts again there. A slow, stuck or spent bullet, or one outside the level's box, is removed.
///
/// The rules keep no state: the bullets belong to the world, the config and materials to the game's static data.
#[derive(Clone, Copy, Debug)]
pub struct Ballistics<'a> {
  config: &'a BallisticsConfig,
  materials: &'a BulletMaterials,
}

impl Ballistics<'_> {
  /// Random domain of pellet dispersion, one stream per shot.
  const SPREAD_DOMAIN: u64 = RandomAddress::domain("ballistics.spread");

  /// Random domain of impacts, one stream per bullet and tick.
  const IMPACT_DOMAIN: u64 = RandomAddress::domain("ballistics.impact");

  /// Fires this tick's rounds, then flies every bullet for the step, new ones included, and keeps those still flying in
  /// order.
  ///
  /// # Errors
  ///
  /// Returns an error when the level's physics refuses a ray query.
  pub fn step(time: &LoopTime, context: BallisticsContext<'_>) -> XrfResult<()> {
    let BallisticsContext {
      config,
      materials,
      bullets,
      random,
      shots,
      physics,
      targets,
      player,
      hits,
    } = context;
    let ballistics: Ballistics<'_> = Ballistics { config, materials };

    for shot in shots {
      let mut spread: RandomStream = random.next(Self::SPREAD_DOMAIN, shot.weapon, time.tick);

      for _ in 0..shot.pellets {
        let direction: Vec3 = Self::disperse(shot.aim.direction, shot.dispersion, &mut spread);

        bullets.push(Bullet::fire(shot, direction));
      }
    }

    let delta: f32 = time.step.as_secs_f32();
    let flying: Vec<Bullet> = std::mem::take(bullets);

    for mut bullet in flying {
      // Fragments have no weapon of their own, and one object's streams are numbered.
      let object: ObjectId = bullet.source.get_weapon().unwrap_or(bullet.owner);
      let mut flight: FlightContext<'_> = FlightContext {
        physics,
        targets,
        player,
        random: random.next(Self::IMPACT_DOMAIN, object, time.tick),
        hits: &mut *hits,
      };

      if ballistics.fly(&mut bullet, delta, &mut flight)? {
        bullets.push(bullet);
      }
    }

    Ok(())
  }

  pub(crate) fn get_config(&self) -> &BallisticsConfig {
    self.config
  }

  pub(crate) fn get_materials(&self) -> &BulletMaterials {
    self.materials
  }
}
