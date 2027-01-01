use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use xrf_game_ballistics::{Explosion, ExplosionDefinition, ExplosionDefinitions};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::EngineSpace;
use xrf_visual::LightSource;
use xrf_world::{WorldHostAnchor, WorldHostEffect, WorldHostLight};

use crate::visual::game_effect_group::GameEffectGroup;
use crate::visual::game_explosion_light::GameExplosionLight;
use crate::visual::game_fading_light::GameFadingLight;
use crate::visual::game_shown_explosions::GameShownExplosions;

/// Particles and lights of the explosions that go off, by their definitions.
///
/// They are kept here until the world takes them and never reach game state.
pub(crate) struct GameExplosions {
  definitions: Arc<ExplosionDefinitions>,
  shown: Mutex<GameShownExplosions>,
}

impl GameExplosions {
  pub(crate) fn new(definitions: Arc<ExplosionDefinitions>) -> Self {
    Self {
      definitions,
      shown: Mutex::default(),
    }
  }

  /// Adds the particles and light of `explosion`, which went off at the loop's time `at`.
  pub(crate) fn show(&self, explosion: &Explosion, at: Duration) {
    let Some(ExplosionDefinition { particles, light, .. }) = self.definitions.get(&explosion.entity) else {
      return;
    };
    let position: Vec3 = EngineSpace::mirror(explosion.get_source());
    let mut shown: MutexGuard<'_, GameShownExplosions> = self.lock();

    if let Some(particles) = particles {
      shown.started.push(WorldHostEffect {
        anchor: WorldHostAnchor::Position(position),
        particles: Arc::from(particles.as_str()),
        is_following: false,
      });
    }

    if let Some(light) = light {
      shown.lit += 1;

      let key: u64 = shown.lit;

      shown.lights.push(GameExplosionLight {
        key,
        position,
        light: GameFadingLight {
          lit: at,
          color: light.color,
          range: light.range,
          time: light.time,
        },
      });
    }
  }

  /// Forgets every explosion: the lights still fading and the particles the world has not taken.
  pub(crate) fn forget(&self) {
    let mut shown: MutexGuard<'_, GameShownExplosions> = self.lock();

    shown.started.clear();
    shown.lights.clear();
  }

  /// Moves the particles started since the last call into `effects`.
  pub(crate) fn take_effects(&self, effects: &mut Vec<WorldHostEffect>) {
    effects.append(&mut self.lock().started);
  }

  /// Appends the lights that still fade at the loop's time `now`, and drops the others.
  ///
  /// Only their colour fades. X-Ray shrinks the range too, which would draw the shadows anew each frame.
  pub(crate) fn append_lights(&self, now: Duration, lights: &mut Vec<WorldHostLight>) {
    self
      .lock()
      .lights
      .retain(|GameExplosionLight { key, position, light }| {
        let share: Option<f32> = light.get_share(now);

        lights.extend(share.map(|share| WorldHostLight {
          key: GameEffectGroup::Explosion.get_key(*key, 0),
          anchor: WorldHostAnchor::Position(*position),
          source: LightSource::Explosion,
          color: light.color * share,
          range: light.range,
          is_shadowed: true,
        }));

        share.is_some()
      });
  }

  fn lock(&self) -> MutexGuard<'_, GameShownExplosions> {
    self.shown.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
