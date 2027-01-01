use std::sync::Arc;

use xray_particles::{ParticleEffect, ParticleEffectCollision, ParticleEffectFlags};
use xrf_math::EPS;
use xrf_math::glam::{Mat4, Vec3};

use crate::actions::particle_action_step::ParticleActionStep;
use crate::instance::particle_running_action::ParticleRunningAction;
use crate::particle_collider::ParticleCollider;
use crate::particle_update_context::ParticleUpdateContext;
use crate::pool::particle::Particle;
use crate::pool::particle_bounds::ParticleBounds;
use crate::pool::particle_event::ParticleEvent;
use crate::pool::particle_pool::ParticlePool;

/// `PS::CParticleEffect`: one playing copy of an effect, stepped at the engine's fixed rate.
pub struct ParticleEffectInstance {
  definition: Arc<ParticleEffect>,
  /// Index of the definition in its library.
  index: u32,
  flags: ParticleEffectFlags,
  actions: Vec<ParticleRunningAction>,
  pool: ParticlePool,
  /// `m_Frame.m_iFrameCount` and `m_fSpeed`, or the engine's defaults when the effect has no frame chunk.
  frame_count: u32,
  frame_speed: f32,
  /// `m_fElapsedLimit`: seconds left before a time-limited effect stops itself.
  elapsed_limit: f32,
  /// `m_MemDT`: milliseconds accumulated towards the next step.
  memory_milliseconds: u32,
  is_playing: bool,
  is_stopping: bool,
  /// `m_InitialPosition`: the last placement.
  initial_position: Vec3,
  bounds: ParticleBounds,
}

impl ParticleEffectInstance {
  /// Frame count and speed of `SFrame::InitDefault`.
  const DEFAULT_FRAME_COUNT: u32 = 16;
  const DEFAULT_FRAME_SPEED: f32 = 24.0;

  /// Most steps per update, as in the engine (99 ms), so a long pause is not simulated in full.
  const MAX_STEPS: u32 = 3;

  /// Most collision picks per particle in one step.
  const MAX_PICKS: u32 = 2;

  /// Creates a stopped copy of the definition at `index` of its library, `Compile`, with a random sequence started from
  /// `seed`.
  pub fn new(definition: Arc<ParticleEffect>, index: u32, seed: i32) -> Self {
    let flags: ParticleEffectFlags = ParticleEffectFlags(definition.flags);
    let (frame_count, frame_speed) = definition
      .frame
      .as_ref()
      .map_or((Self::DEFAULT_FRAME_COUNT, Self::DEFAULT_FRAME_SPEED), |frame| {
        (frame.frame_count, frame.frame_speed)
      });
    let mut pool: ParticlePool = ParticlePool::new(definition.max_particles as usize, seed);

    // A frame chunk with no frames starts every particle on the first, where the engine would divide by zero.
    if flags.is(ParticleEffectFlags::RANDOM_FRAME) {
      pool = pool.with_random_frames(i32::try_from(frame_count.max(1)).unwrap_or(i32::MAX));
    }

    if flags.is(ParticleEffectFlags::ANIMATED | ParticleEffectFlags::RANDOM_PLAYBACK) {
      pool = pool.with_random_playback();
    }

    Self {
      actions: definition.actions.iter().map(ParticleRunningAction::from).collect(),
      flags,
      index,
      pool,
      frame_count,
      frame_speed,
      elapsed_limit: Self::read_time_limit(&definition, flags).unwrap_or(0.0),
      memory_milliseconds: 0,
      is_playing: false,
      is_stopping: false,
      initial_position: Vec3::ZERO,
      bounds: ParticleBounds::around_point(Vec3::ZERO),
      definition,
    }
  }

  /// Records births and deaths for an owning group, as `SetBirthDeadCB` does.
  pub(crate) fn with_events(mut self) -> Self {
    self.pool = self.pool.with_events();
    self
  }

  pub fn get_definition(&self) -> &ParticleEffect {
    &self.definition
  }

  /// Returns the index of the effect's definition in its library, in the order of
  /// [`ParticleLibrary::list_effects`](crate::ParticleLibrary::list_effects).
  pub fn get_index(&self) -> u32 {
    self.index
  }

  pub fn get_pool(&self) -> &ParticlePool {
    &self.pool
  }

  pub fn get_bounds(&self) -> ParticleBounds {
    self.bounds
  }

  pub fn is_playing(&self) -> bool {
    self.is_playing
  }

  /// Returns the seconds the effect plays, or `None` without a time limit: `GetTimeLimit`.
  pub fn get_time_limit(&self) -> Option<f32> {
    Self::read_time_limit(&self.definition, self.flags)
  }

  /// Returns whether the effect has no time limit or a negative one, `IsLooped`.
  pub fn is_looped(&self) -> bool {
    self.get_time_limit().is_none_or(|limit| limit < 0.0)
  }

  /// Starts the effect, `Play`.
  pub fn play(&mut self) {
    self.is_stopping = false;
    self.is_playing = true;

    for action in &mut self.actions {
      action.play();
    }
  }

  /// Silences the sources, `Stop`. Live particles play out when deferred, or go at once.
  pub fn stop(&mut self, is_deferred: bool) {
    for action in &mut self.actions {
      action.stop();
    }

    if is_deferred {
      self.is_stopping = true;
    } else {
      self.pool.clear();
      self.is_playing = false;
    }
  }

  /// Places every action in world space and passes the parent's velocity to the sources: `UpdateParent` without
  /// `XFORM`.
  pub fn update_parent(&mut self, matrix: &Mat4, velocity: Vec3) {
    self.initial_position = matrix.w_axis.truncate();

    for action in &mut self.actions {
      action.transform(matrix, velocity);
    }
  }

  /// Takes the births and deaths recorded since the last call, when [`Self::with_events`] was used.
  pub(crate) fn take_events(&mut self) -> Vec<ParticleEvent> {
    self.pool.take_events()
  }

  /// Accumulates the milliseconds passed and takes whole engine steps, at most three: `OnFrame`.
  pub fn update(&mut self, frame_milliseconds: u32, context: &ParticleUpdateContext<'_>) {
    if !self.is_playing {
      self.bounds = ParticleBounds::around_point(self.initial_position);

      return;
    }

    let step_milliseconds: u32 = context.profile.get_step_milliseconds();
    let step_seconds: f32 = context.profile.get_step_seconds();
    let mut steps: u32 = 0;

    self.memory_milliseconds += frame_milliseconds;

    if self.memory_milliseconds >= step_milliseconds {
      steps = (self.memory_milliseconds / step_milliseconds).min(Self::MAX_STEPS);
      self.memory_milliseconds %= step_milliseconds;
    }

    for _ in 0..steps {
      if let Some(time_limit) = self.get_time_limit()
        && !self.is_stopping
      {
        self.elapsed_limit -= step_seconds;

        if self.elapsed_limit < 0.0 {
          self.elapsed_limit = time_limit;
          self.stop(true);

          break;
        }
      }

      let mut step: ParticleActionStep<'_> = ParticleActionStep::new(step_seconds, context.profile);

      for action in &mut self.actions {
        action.execute(&mut self.pool, &mut step);
      }

      if self
        .flags
        .is(ParticleEffectFlags::FRAMED | ParticleEffectFlags::ANIMATED)
      {
        self.animate(step_seconds);
      }

      if self.flags.is(ParticleEffectFlags::COLLISION)
        && let Some(collider) = context.collider
      {
        self.collide(step_seconds, collider);
      }

      if !self.pool.is_empty() {
        self.bounds = self.measure_bounds();
      }

      if self.is_stopping && self.pool.is_empty() {
        self.is_playing = false;
        self.is_stopping = false;

        break;
      }
    }
  }

  /// Advances each particle's frame by the speed, wrapping, and backwards for a reversed one: `ExecuteAnimate`.
  fn animate(&mut self, dt: f32) {
    let count: f32 = self.frame_count as f32;
    let advance: f32 = self.frame_speed * dt;

    for m in self.pool.get_particles_mut() {
      let mut frame: f32 = f32::from(m.frame) / 255.0 + if m.is_reversed { -advance } else { advance };

      if frame > count {
        frame -= count;
      }

      if frame < 0.0 {
        frame += count;
      }

      m.frame = (frame * 255.0).floor() as u16;
    }
  }

  /// Picks along each particle's last move, `ExecuteCollision`. A contact removes the particle, or reflects it with
  /// friction and resilience and picks again, twice at most.
  fn collide(&mut self, dt: f32, collider: &dyn ParticleCollider) {
    let collision: ParticleEffectCollision = self.definition.collision.clone().unwrap_or_default();
    let is_deleting: bool = self.flags.is(ParticleEffectFlags::COLLISION_DELETE);
    let is_dynamic: bool = self.flags.is(ParticleEffectFlags::COLLISION_DYNAMIC);

    // Backwards, so the particle moved into a removed one's place has already been tested.
    for index in (0..self.pool.len()).rev() {
      let mut picks: u32 = 0;

      loop {
        let m: Particle = self.pool.get_particles()[index];
        let travel: Vec3 = m.position - m.previous_position;
        let distance: f32 = travel.length();

        if distance < EPS {
          self.pool.get_particles_mut()[index].position = m.previous_position;

          break;
        }

        let Some(contact) = collider.pick(m.previous_position, travel / distance, distance, is_dynamic) else {
          break;
        };

        picks += 1;

        if is_deleting {
          self.pool.remove(index);

          break;
        }

        let normal_velocity: Vec3 = contact.normal * m.velocity.dot(contact.normal);
        let tangent: Vec3 = m.velocity - normal_velocity;
        let velocity: Vec3 = if tangent.length_squared() <= collision.collide_sqr_cutoff {
          tangent - normal_velocity * collision.collide_resilience
        } else {
          tangent * collision.collide_one_minus_friction - normal_velocity * collision.collide_resilience
        };
        let particle: &mut Particle = &mut self.pool.get_particles_mut()[index];

        particle.velocity = velocity;
        particle.position = m.previous_position + velocity * dt;

        if picks >= Self::MAX_PICKS {
          break;
        }
      }
    }
  }

  /// Returns the box of the particles' positions, grown by the largest particle size.
  fn measure_bounds(&self) -> ParticleBounds {
    let mut min: Vec3 = Vec3::splat(f32::MAX);
    let mut max: Vec3 = Vec3::splat(f32::MIN);
    let mut size: f32 = 0.0;

    for m in self.pool.get_particles() {
      min = min.min(m.position);
      max = max.max(m.position);
      size = size.max(m.size.max_element());
    }

    ParticleBounds {
      min: min - Vec3::splat(size),
      max: max + Vec3::splat(size),
    }
  }

  fn read_time_limit(definition: &ParticleEffect, flags: ParticleEffectFlags) -> Option<f32> {
    if flags.is(ParticleEffectFlags::TIME_LIMIT) {
      Some(definition.time_limit.unwrap_or(0.0))
    } else {
      None
    }
  }
}
