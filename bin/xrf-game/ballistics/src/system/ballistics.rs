use std::convert::Infallible;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectLifecycle, StateDigest, StateHasher};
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
/// there; it falls out of the flight once slow, past its range, out of the level's box or stuck.
#[derive(Debug)]
pub struct Ballistics {
  config: BallisticsConfig,
  materials: Arc<BulletMaterials>,
  bullets: Vec<Bullet>,
}

impl Ballistics {
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("ballistics");

  /// Creates the flight by `config` through `materials`.
  pub fn new(config: BallisticsConfig, materials: Arc<BulletMaterials>) -> Self {
    Self {
      config,
      materials,
      bullets: Vec::new(),
    }
  }

  /// Returns the bullets in flight.
  pub fn get_bullets(&self) -> &[Bullet] {
    &self.bullets
  }

  /// Drops every bullet in flight, as a level change leaves them behind.
  pub fn clear(&mut self) {
    self.bullets.clear();
  }

  pub(crate) fn get_config(&self) -> &BallisticsConfig {
    &self.config
  }

  pub(crate) fn get_materials(&self) -> &BulletMaterials {
    &self.materials
  }
}

impl StateDigest for Ballistics {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      // Read from the tree at the game's start; no step writes them.
      config: _,
      materials: _,
      bullets,
    } = self;

    bullets.digest(hasher);
  }
}

impl LoopSystem for Ballistics {
  /// No external commands: rounds come from the systems firing them.
  type Command = Infallible;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = BallisticsContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: Infallible, (): ()) -> LoopOutcome<Infallible> {
    match command {}
  }

  /// Fires this tick's rounds, each pellet dispersed in turn, then flies every bullet the step's time, those fired
  /// first included, and keeps those still flying in order.
  fn step(&mut self, time: &LoopTime, context: BallisticsContext<'_>) -> XrfResult<()> {
    let BallisticsContext {
      seed,
      shots,
      physics,
      targets,
      hits,
    } = context;
    let mut random: RandomStream = RandomStream::new(
      seed,
      RandomAddress {
        domain: Self::RANDOM_DOMAIN,
        step: time.tick,
        ..RandomAddress::default()
      },
    );

    for shot in shots {
      for _ in 0..shot.pellets {
        let direction: Vec3 = Self::disperse(shot.direction, (shot.dispersion, &mut random));

        self.bullets.push(Bullet::fire(shot, direction));
      }
    }

    let delta: f32 = time.step.as_secs_f32();
    let mut flight: FlightContext<'_> = FlightContext {
      physics,
      targets,
      random: &mut random,
      hits,
    };
    let flying: Vec<Bullet> = std::mem::take(&mut self.bullets);

    for mut bullet in flying {
      if self.fly(&mut bullet, (delta, &mut flight))? {
        self.bullets.push(bullet);
      }
    }

    Ok(())
  }

  /// Bullets keep their owner's and weapon's ids for their hits alone, whether those objects stay or go.
  fn apply_deferred(&mut self, _lifecycle: &ObjectLifecycle) {}
}
