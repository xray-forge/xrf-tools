use xrf_error::XrfResult;
use xrf_game_loop::LoopTime;
use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::config::ballistics_config::BallisticsConfig;
use crate::config::bullet_materials::BulletMaterials;
use crate::flight::bullet::Bullet;
use crate::system::ballistics_context::BallisticsContext;
use crate::system::flight_context::FlightContext;

/// Bullets in flight, flown in the loop as `CBulletManager` flies them in single player: each round's pellets leave
/// dispersed about its aim (`random_dir`) and fly a step at a time along their trajectory, traced through the level in
/// straight lines no further from the arc than a tenth of a metre. Each face or body's bone shape a line crosses is a
/// hit the bullet passes, ricochets off, sticks in or pierces by its material, and its trajectory starts again from
/// there; it falls out of the flight once slow, past its range, out of the level's box or stuck. The rules keep no
/// state: the bullets are the world's, the config and materials the game's static data.
#[derive(Clone, Copy, Debug)]
pub struct Ballistics<'a> {
  config: &'a BallisticsConfig,
  materials: &'a BulletMaterials,
}

impl Ballistics<'_> {
  /// Kind of the draws dispersing a shot's pellets, one stream a shot.
  const SPREAD_DOMAIN: u64 = RandomAddress::domain("ballistics.spread");

  /// Kind of the draws deciding what a bullet does meeting a surface, one stream a bullet each tick it flies.
  const IMPACT_DOMAIN: u64 = RandomAddress::domain("ballistics.impact");

  /// Fires this tick's rounds, each pellet dispersed in turn, then flies every bullet the step's time, those fired
  /// first included, and keeps those still flying in order.
  ///
  /// # Errors
  ///
  /// Returns a ray query the level's physics refused.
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
        let direction: Vec3 = Self::disperse(shot.aim.direction, (shot.dispersion, &mut spread));

        bullets.push(Bullet::fire(shot, direction));
      }
    }

    let delta: f32 = time.step.as_secs_f32();
    let flying: Vec<Bullet> = std::mem::take(bullets);

    for mut bullet in flying {
      let mut flight: FlightContext<'_> = FlightContext {
        physics,
        targets,
        player,
        random: random.next(Self::IMPACT_DOMAIN, bullet.weapon, time.tick),
        hits: &mut *hits,
      };

      if ballistics.fly(&mut bullet, (delta, &mut flight))? {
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
