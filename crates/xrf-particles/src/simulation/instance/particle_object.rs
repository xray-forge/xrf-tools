use xrf_math::glam::{Mat4, Vec3};

use crate::simulation::instance::particle_instance::ParticleInstance;
use crate::simulation::particle_update_context::ParticleUpdateContext;

/// `CParticlesObject`: a placed effect or group, updated every frame in view and otherwise on a distance-based
/// schedule.
pub struct ParticleObject {
  instance: ParticleInstance,
  /// `dwLastTime`: milliseconds of the last update.
  last_time: u64,
  /// Milliseconds of the next scheduled update.
  next_scheduled: u64,
  /// `m_bLooped`: whether it plays until stopped, its time limit not positive.
  is_looped: bool,
  /// `m_bStopping`: whether a stop was requested.
  is_stopping: bool,
}

impl ParticleObject {
  /// Milliseconds `Play` backdates the last update by, so the first update takes a step.
  const PLAY_BACKDATE: u64 = 33;

  /// Bounds of the scheduler's interval in milliseconds: `max(30, t_min = 20)` and `(1000 + t_max = 50) / 2`.
  const SCHEDULE_MIN: u32 = 30;
  const SCHEDULE_MAX: u32 = 525;

  /// Distance in metres at which the interval reaches its maximum, from `shedule_Scale`.
  const SCHEDULE_DISTANCE: f32 = 200.0;

  pub fn new(instance: ParticleInstance) -> Self {
    Self {
      is_looped: instance.get_time_limit() <= 0.0,
      instance,
      last_time: 0,
      next_scheduled: 0,
      is_stopping: false,
    }
  }

  pub fn get_instance(&self) -> &ParticleInstance {
    &self.instance
  }

  pub fn is_looped(&self) -> bool {
    self.is_looped
  }

  pub fn is_playing(&self) -> bool {
    self.instance.is_playing()
  }

  pub fn is_stopping(&self) -> bool {
    self.is_stopping
  }

  /// Places the effect or group in world space, `UpdateParent`.
  pub fn update_parent(&mut self, matrix: &Mat4, velocity: Vec3) {
    self.instance.update_parent(matrix, velocity);
  }

  /// Starts playing and takes a first update as if 33 ms had passed, `Play`.
  pub fn play(&mut self, now: u64, context: &ParticleUpdateContext<'_>) {
    self.instance.play();
    self.last_time = now.saturating_sub(Self::PLAY_BACKDATE);
    self.perform(now, context);
    self.is_stopping = false;
  }

  pub fn stop(&mut self, is_deferred: bool) {
    self.instance.stop(is_deferred);
    self.is_stopping = true;
  }

  /// Returns whether [`Self::advance`] would update it: in view, or due on the schedule.
  pub fn is_due(&self, now: u64, is_in_view: bool) -> bool {
    is_in_view || now >= self.next_scheduled
  }

  /// Takes the scheduled update when due, then the drawn update when in view (`shedule_Update`, `renderable_Render`).
  /// Returns whether either advanced time.
  pub fn advance(&mut self, now: u64, view: Vec3, is_in_view: bool, context: &ParticleUpdateContext<'_>) -> bool {
    let mut is_updated: bool = false;

    if now >= self.next_scheduled {
      is_updated |= self.perform(now, context);

      let (center, _) = self.instance.get_bounds().get_sphere();

      self.next_scheduled = now + u64::from(Self::get_schedule_interval(view.distance(center)));
    }

    if is_in_view {
      is_updated |= self.perform(now, context);
    }

    is_updated
  }

  /// Returns `CSheduler`'s interval in milliseconds for an object at a distance from the view.
  pub fn get_schedule_interval(distance: f32) -> u32 {
    let scale: f32 = distance / Self::SCHEDULE_DISTANCE;
    let interval: u32 = Self::SCHEDULE_MIN
      .saturating_add_signed((((Self::SCHEDULE_MAX - Self::SCHEDULE_MIN) as f32) * scale).floor() as i32);

    interval.clamp(Self::SCHEDULE_MIN, Self::SCHEDULE_MAX)
  }

  /// Updates by the milliseconds since the last update, if any passed: `PerformAllTheWork`.
  fn perform(&mut self, now: u64, context: &ParticleUpdateContext<'_>) -> bool {
    let elapsed: u64 = now.saturating_sub(self.last_time);
    let is_elapsed: bool = elapsed > 0;

    if is_elapsed {
      self.instance.update(elapsed.min(u64::from(u32::MAX)) as u32, context);
      self.last_time = now;
    }

    is_elapsed
  }
}

#[cfg(test)]
mod tests {
  use super::ParticleObject;

  #[test]
  fn schedules_near_objects_often_and_far_ones_at_the_cap() {
    assert_eq!(ParticleObject::get_schedule_interval(0.0), 30);
    // 30 + floor(495 * 0.5).
    assert_eq!(ParticleObject::get_schedule_interval(100.0), 277);
    assert_eq!(ParticleObject::get_schedule_interval(1_000.0), 525);
  }
}
