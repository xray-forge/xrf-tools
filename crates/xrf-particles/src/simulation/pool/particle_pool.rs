use crate::simulation::domain::particle_random::ParticleRandom;
use crate::simulation::pool::particle::Particle;
use crate::simulation::pool::particle_event::ParticleEvent;

/// `PAPI::ParticleEffect`: an effect's live particles, random sequence and birth rules.
#[derive(Clone, Debug)]
pub struct ParticlePool {
  particles: Vec<Particle>,
  max_particles: usize,
  random: ParticleRandom,
  /// `m_iFrameCount` when `dfRandomFrame` starts each particle on a random frame.
  random_frames: Option<i32>,
  /// `dfAnimated` with `dfRandomPlayback`: half the particles play their frames backwards.
  is_random_playback: bool,
  /// Births and deaths since last taken, kept only when the owner asks for them (`b_cb`, `d_cb`).
  events: Option<Vec<ParticleEvent>>,
}

impl ParticlePool {
  /// Creates an empty pool of up to `max_particles`. That count comes from the file, so nothing is reserved for it.
  pub(crate) fn new(max_particles: usize, seed: i32) -> Self {
    Self {
      particles: Vec::new(),
      max_particles,
      random: ParticleRandom::new(seed),
      random_frames: None,
      is_random_playback: false,
      events: None,
    }
  }

  /// Starts each new particle on a random frame of `frame_count`.
  pub(crate) fn with_random_frames(mut self, frame_count: i32) -> Self {
    self.random_frames = Some(frame_count);
    self
  }

  /// Plays the frames of half the new particles backwards.
  pub(crate) fn with_random_playback(mut self) -> Self {
    self.is_random_playback = true;
    self
  }

  /// Records births and deaths for the owner to take.
  pub(crate) fn with_events(mut self) -> Self {
    self.events = Some(Vec::new());
    self
  }

  pub fn len(&self) -> usize {
    self.particles.len()
  }

  pub fn is_empty(&self) -> bool {
    self.particles.is_empty()
  }

  pub fn get_max_particles(&self) -> usize {
    self.max_particles
  }

  pub fn get_particles(&self) -> &[Particle] {
    &self.particles
  }

  pub(crate) fn get_particles_mut(&mut self) -> &mut [Particle] {
    &mut self.particles
  }

  pub(crate) fn get_random(&mut self) -> &mut ParticleRandom {
    &mut self.random
  }

  /// Returns the particles and the random sequence together, for an action drawing a number per particle.
  pub(crate) fn split_mut(&mut self) -> (&mut [Particle], &mut ParticleRandom) {
    (&mut self.particles, &mut self.random)
  }

  /// Appends a particle unless the pool is full, choosing its frame and play direction, and records its birth: `Add`.
  pub(crate) fn add(&mut self, mut particle: Particle) -> bool {
    if self.particles.len() >= self.max_particles {
      return false;
    }

    if let Some(frame_count) = self.random_frames {
      particle.frame = (self.random.next_below(frame_count) as f32 * 255.0).floor() as u16;
    }

    if self.is_random_playback && self.random.next_below(2) != 0 {
      particle.is_reversed = true;
    }

    if let Some(events) = &mut self.events {
      events.push(ParticleEvent::Birth(particle));
    }

    self.particles.push(particle);

    true
  }

  /// Records the particle's death, then moves the last one into its place: `Remove`.
  pub(crate) fn remove(&mut self, index: usize) {
    if self.particles.is_empty() {
      return;
    }

    if let Some(events) = &mut self.events {
      events.push(ParticleEvent::Death {
        index,
        particle: self.particles[index],
      });
    }

    self.particles.swap_remove(index);
  }

  /// Drops every particle without recording deaths, as an immediate stop does (`p_count = 0`).
  pub(crate) fn clear(&mut self) {
    self.particles.clear();
  }

  /// Takes the births and deaths recorded since the last call, oldest first.
  pub(crate) fn take_events(&mut self) -> Vec<ParticleEvent> {
    self.events.as_mut().map(std::mem::take).unwrap_or_default()
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::ParticlePool;
  use crate::simulation::pool::particle::Particle;
  use crate::simulation::pool::particle_event::ParticleEvent;

  fn add_at(pool: &mut ParticlePool, x: f32) -> bool {
    pool.add(Particle {
      previous_position: Vec3::ZERO,
      ..Particle::born(Vec3::new(x, 0.0, 0.0), Vec3::ZERO)
    })
  }

  #[test]
  fn refuses_a_particle_past_the_limit() {
    let mut pool: ParticlePool = ParticlePool::new(2, 1);

    assert!(add_at(&mut pool, 0.0));
    assert!(add_at(&mut pool, 1.0));
    assert!(!add_at(&mut pool, 2.0));
    assert_eq!(pool.len(), 2);
  }

  #[test]
  fn moves_the_last_particle_into_a_removed_one() {
    let mut pool: ParticlePool = ParticlePool::new(3, 1).with_events();

    add_at(&mut pool, 0.0);
    add_at(&mut pool, 1.0);
    add_at(&mut pool, 2.0);
    pool.remove(0);

    assert_eq!(pool.get_particles()[0].position.x, 2.0);
    assert_eq!(pool.get_particles()[1].position.x, 1.0);

    let events: Vec<ParticleEvent> = pool.take_events();

    assert_eq!(events.len(), 4);
    assert!(matches!(events[3], ParticleEvent::Death { index: 0, particle } if particle.position.x == 0.0));
    assert!(pool.take_events().is_empty());
  }

  #[test]
  fn starts_a_particle_on_a_random_frame_times_255() {
    // `randI(16)` from seed one is 41 % 16 = 9.
    let mut pool: ParticlePool = ParticlePool::new(1, 1).with_random_frames(16);

    add_at(&mut pool, 0.0);

    assert_eq!(pool.get_particles()[0].frame, 9 * 255);
  }
}
