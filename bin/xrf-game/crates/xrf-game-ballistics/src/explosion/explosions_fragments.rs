use std::f32::consts::TAU;

use xrf_math::glam::Vec3;
use xrf_random::{RandomAddress, RandomStream};

use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_context::ExplosionContext;
use crate::explosion::explosion_fragments::ExplosionFragments;
use crate::explosion::explosions::Explosions;
use crate::flight::bullet::Bullet;

impl Explosions {
  /// Random domain of the directions of fragments, one stream per explosion.
  const FRAGMENT_DOMAIN: u64 = RandomAddress::domain("ballistics.fragments");

  /// Adds the `fragments` of `explosion` to the bullets, each leaving `source` in a direction drawn at `tick`.
  pub(crate) fn throw_fragments(
    fragments: &ExplosionFragments,
    explosion: &Explosion,
    source: Vec3,
    tick: u64,
    context: &mut ExplosionContext<'_>,
  ) {
    let mut random: RandomStream = context.random.next(Self::FRAGMENT_DOMAIN, explosion.owner, tick);

    for _ in 0..fragments.count {
      let direction: Vec3 = Self::draw_direction(&mut random);

      context
        .bullets
        .push(Bullet::throw(fragments, explosion, source, direction));
    }
  }

  /// Draws a unit vector, every direction being as likely.
  ///
  /// X-Ray's `random_dir` favours those near the z axis.
  fn draw_direction(random: &mut RandomStream) -> Vec3 {
    let height: f32 = random.next_f32() * 2.0 - 1.0;
    let around: f32 = random.next_f32() * TAU;
    let radius: f32 = (1.0 - height * height).max(0.0).sqrt();

    Vec3::new(radius * around.cos(), height, radius * around.sin()).normalize_or(Vec3::Y)
  }
}
