use std::time::Duration;

use xrf_engine_target::XrayEngine;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_core::ProxyHandle;

use crate::contract::weather::world_ambient_effect_report::WorldAmbientEffectReport;
use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::host::world_ambient::WorldAmbient;
use crate::host::world_ambient_effect::WorldAmbientEffect;
use crate::level::ambient::ambient_frame::AmbientFrame;
use crate::level::ambient::ambient_gust::AmbientGust;
use crate::level::ambient::ambient_wind::AmbientWind;
use crate::level::ambient::started_effect::StartedEffect;
use crate::level::particles::particle_emitter::ParticleEmitter;
use crate::level::particles::particle_simulation::ParticleSimulation;
use crate::level::particles::particle_stop::ParticleStop;
use crate::level::particles::placed_effect::PlacedEffect;
use crate::random_generator::RandomGenerator;

/// Seed of the schedule's random draws, the same on every level open so a driven capture repeats the same effects.
const SEED: u64 = 0x5EED_AB1E;

/// First seed of the played effects' simulations, clear of the placed systems' seeds.
const FIRST_EFFECT_SEED: i32 = 1 << 24;

/// Ambient effects of the weather near the camera and the wind they bring, as `CGamePersistent::WeathersUpdate` plays
/// them.
///
/// One effect plays at a time, and only outdoors. It is picked at random from the ambient once the wait drawn at the
/// last start has passed, and placed at the camera plus its offset. It stops when its life time is up or the camera
/// goes indoors, and leaves the scene once its particles have died.
pub(crate) struct LevelAmbientEffects {
  random: RandomGenerator,
  /// Times on the engine's clock, `ambient_effect_next_time` and `ambient_effect_stop_time`.
  next_time: Duration,
  stop_time: Duration,
  /// Playing effect, `ambient_particles`.
  playing: Option<PlayingEffect>,
  played: i32,
  /// Whether the next update plays an effect at once, whatever is playing or due.
  is_forced: bool,
  wind: AmbientWind,
  /// Effect started since the last take.
  started: Option<StartedEffect>,
}

/// Playing effect: its emitter, the names it is reported by, and whether it was stopped.
struct PlayingEffect {
  emitter: ProxyHandle<ParticleEmitter>,
  name: String,
  particles: String,
  is_stopping: bool,
}

impl Default for LevelAmbientEffects {
  fn default() -> Self {
    Self {
      random: RandomGenerator::new(SEED),
      next_time: Duration::ZERO,
      stop_time: Duration::ZERO,
      playing: None,
      played: 0,
      is_forced: false,
      wind: AmbientWind::default(),
      started: None,
    }
  }
}

impl LevelAmbientEffects {
  /// Advances the ambient effects and their wind by a frame in the engine's order, playing them in `simulation`.
  ///
  /// `outdoors` is the camera's position in engine space, `None` while indoors; `now` is on the engine's clock.
  pub(crate) fn update(
    &mut self,
    simulation: &mut ParticleSimulation,
    frame: Option<AmbientFrame<'_>>,
    outdoors: Option<Vec3>,
    now: Duration,
  ) {
    if let Some(playing) = &self.playing
      && simulation.is_finished(playing.emitter)
    {
      self.release(simulation);
    }

    self.wind.blow(now);

    if self.is_forced {
      self.is_forced = false;
      self.release(simulation);
      self.next_time = Duration::ZERO;
    }

    if let Some(eye) = outdoors
      && self.playing.is_none()
      && now > self.next_time
      && let Some(frame) = frame
    {
      self.start(simulation, frame, eye, now);
    }

    self.wind.rise(now);

    if outdoors.is_none() || now >= self.stop_time {
      // Deferred `Stop()`: no new particles, while the emitted ones live on.
      if let Some(playing) = &mut self.playing
        && !playing.is_stopping
      {
        playing.is_stopping = true;
        simulation.stop(playing.emitter, PlacedEffect::Idle, ParticleStop::Deferred);
      }

      self.wind.calm();
    }

    self.wind.fall(now);
  }

  /// Returns the wind of this frame.
  pub(crate) fn get_gust(&self) -> AmbientGust {
    self.wind.get_gust()
  }

  /// Takes the effect started since the last call.
  pub(crate) fn take_started(&mut self) -> Option<StartedEffect> {
    self.started.take()
  }

  /// Ends the current effect and plays another on the next update when outdoors, without waiting.
  pub(crate) fn play_now(&mut self) {
    self.is_forced = true;
  }

  /// Resets to the level's first frame: removes the playing effect, makes the next one due at once, and restarts the
  /// random draws and the wind.
  ///
  /// `simulation` is `None` until the level's particles are read, while nothing plays.
  pub(crate) fn restart(&mut self, simulation: Option<&mut ParticleSimulation>) {
    if let Some(simulation) = simulation {
      self.release(simulation);
    }

    *self = Self::default();
  }

  /// Reports the state at `now` on the engine's clock; `is_indoors` is left false for the camera's estimate to fill.
  pub(crate) fn report(&self, now: Duration) -> WorldAmbientReport {
    WorldAmbientReport {
      effect: self.playing.as_ref().map(|playing| WorldAmbientEffectReport {
        name: playing.name.clone(),
        particles: playing.particles.clone(),
        remaining: if playing.is_stopping {
          Duration::ZERO
        } else {
          self.stop_time.saturating_sub(now)
        },
      }),
      is_indoors: false,
      wait: self.next_time.saturating_sub(now),
      played: self.played.cast_unsigned(),
    }
  }

  /// Removes the playing effect and its particles.
  pub(crate) fn release(&mut self, simulation: &mut ParticleSimulation) {
    if let Some(playing) = self.playing.take() {
      simulation.remove_emitter(playing.emitter);
    }
  }

  /// Plays a random effect of the frame's ambient (`get_rnd_effect`) near `eye`, and draws the next start
  /// (`get_rnd_effect_time`).
  ///
  /// An ambient without effects plays none and draws nothing.
  fn start(&mut self, simulation: &mut ParticleSimulation, frame: AmbientFrame<'_>, eye: Vec3, now: Duration) {
    // `Current[data_set]`, drawn only when the keyframes' ambients differ and only here where it is read, so the random
    // sequence does not depend on the frame rate.
    let name: Option<&str> = if frame.ambients.is_settled() {
      frame.ambients.names[0].as_deref()
    } else {
      frame.ambients.pick(self.random.next_fraction())
    };
    let Some(ambient) = name.and_then(|name| frame.level.ambients.get(name)) else {
      return;
    };

    if ambient.effects.is_empty() {
      return;
    }

    let chosen: &str = &ambient.effects[self.draw_index(ambient.effects.len())];

    self.next_time = now.saturating_add(self.draw_period(ambient));

    let Some(effect) = frame.level.ambient_effects.get(chosen) else {
      log::warn!("The ambient effect '{chosen}' is not described");

      return;
    };

    self.stop_time = now.saturating_add(effect.life_time);
    self.wind.start(effect, now);

    let offset: Vec3 = self.draw_offset(effect, simulation.get_engine());

    self.played += 1;
    self.started = Some(StartedEffect {
      name: chosen.to_owned(),
      position: eye + offset,
    });

    // `CParticlesObject::Create`, then `play_at_pos`; an effect missing from the library plays nothing.
    if !simulation.is_known(&effect.particles) {
      log::warn!(
        "The ambient effect '{chosen}' plays '{}', which no effect or group is",
        effect.particles
      );

      return;
    }

    log::info!(
      "Ambient effect '{chosen}' plays '{}' for {:?}, the next in {:?} at the soonest",
      effect.particles,
      effect.life_time,
      self.next_time - now
    );

    let emitter: ProxyHandle<ParticleEmitter> = simulation.add_emitter(
      Mat4::from_translation(eye + offset),
      FIRST_EFFECT_SEED + self.played,
      false,
    );

    simulation.play(emitter, PlacedEffect::Idle, &effect.particles, now);
    self.playing = Some(PlayingEffect {
      emitter,
      name: chosen.to_owned(),
      particles: effect.particles.clone(),
      is_stopping: false,
    });
  }

  /// Draws an index below `count`, `Random.randI(count)`.
  fn draw_index(&mut self, count: usize) -> usize {
    ((self.random.next_fraction() * count as f32) as usize).min(count - 1)
  }

  /// Draws a wait within the ambient's period in whole milliseconds, `Random.randI(min, max)`.
  fn draw_period(&mut self, ambient: &WorldAmbient) -> Duration {
    let least: u64 = ambient.least_period.as_millis() as u64;
    let most: u64 = ambient.most_period.as_millis() as u64;

    Duration::from_millis(least + ((most.saturating_sub(least)) as f32 * self.random.next_fraction()) as u64)
  }

  /// Returns the effect's offset, which the extended engine moves 0.5 to 5 metres either way on each horizontal axis.
  fn draw_offset(&mut self, effect: &WorldAmbientEffect, engine: XrayEngine) -> Vec3 {
    let mut offset: Vec3 = Vec3::from(effect.offset);

    if engine == XrayEngine::Extended {
      offset.x += self.draw_aside();
      offset.z += self.draw_aside();
    }

    offset
  }

  /// Draws the sideways move: `Random.randF(0.5f, 5.f) * (Random.randF(0.f, 1.f) < 0.5f ? -1.f : 1.f)`.
  fn draw_aside(&mut self) -> f32 {
    let distance: f32 = self.random.between(0.5, 5.0);

    if self.random.next_fraction() < 0.5 {
      -distance
    } else {
      distance
    }
  }
}
