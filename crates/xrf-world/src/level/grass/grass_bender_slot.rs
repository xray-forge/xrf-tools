use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderGrassBender;

use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::level::grass::grass_bender_animation::GrassBenderAnimation;

/// Grass bender slot of a level, as in `IGame_Persistent::grass_data`, in renderer space; a free slot has no key and
/// bends nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GrassBenderSlot {
  /// Key of the creature or weapon that holds the slot; `None` while free.
  pub key: Option<u64>,
  pub animation: GrassBenderAnimation,
  pub position: Vec3,
  /// Direction of the push; `None` pushes in every direction.
  pub direction: Option<Vec3>,
  /// Final radius of the bend in metres (`radius`); negative for the settings' radius, zero while free.
  pub radius: f32,
  /// Radius of the bend this frame in metres (`radius_curr`); negative for the settings' radius.
  pub reach: f32,
  /// Current strength and the strength it moves to (`str`, `str_target`).
  pub strength: f32,
  pub target: f32,
  /// Growth time in seconds, multiplied by the speed (`time`).
  pub time: f32,
  /// Rate at which the strength falls, and rate at which the strength and radius grow (`fade`, `speed`).
  pub fade: f32,
  pub speed: f32,
}

impl GrassBenderSlot {
  /// Creates a creature's bender at `position` with the settings' radius, easing from no strength to full.
  pub(crate) fn creature(key: u64, position: Vec3) -> Self {
    Self {
      key: Some(key),
      position,
      radius: -1.0,
      reach: -1.0,
      target: 1.0,
      ..Self::default()
    }
  }

  /// Creates a shot's bender that pushes along the shot over `radius` metres towards strength `target`, with the fade
  /// of 3 and speed of 20 of `IGame_Persistent::GrassBendersAddShot`.
  pub(crate) fn shot(shot: &WorldHostGrassShot, radius: f32, target: f32) -> Self {
    Self {
      key: Some(shot.key),
      animation: GrassBenderAnimation::Explosion,
      position: shot.position,
      direction: Some(shot.direction),
      radius,
      reach: 0.01,
      strength: 0.001,
      target,
      fade: 3.0,
      speed: 20.0,
      ..Self::default()
    }
  }

  /// Advances the bender by `step` seconds, and frees an explosion that has faded out.
  pub(crate) fn animate(&mut self, step: f32) {
    if self.key.is_none() {
      return;
    }

    match self.animation {
      GrassBenderAnimation::Ease => {
        self.strength = Self::ease(self.strength, self.target, 2.0 * step);
      }
      GrassBenderAnimation::Explosion => {
        self.time += step * self.speed;
        self.reach = self.radius * self.time.min(1.0);
        self.target = self.target.min(1.0);

        let rate: f32 = (self.strength - self.target).abs().max(0.1);

        if self.target <= self.strength {
          self.strength -= step * self.fade * rate;
        } else {
          self.strength += step * self.speed * rate;

          if self.strength >= self.target {
            self.target = 0.0;
          }
        }

        if self.strength < 0.0 {
          *self = Self::default();
        }
      }
    }
  }

  /// Returns the bender for the grass draw; a free slot has no strength.
  pub(crate) fn to_render_bender(self) -> RenderGrassBender {
    RenderGrassBender {
      position: self.position,
      direction: self.direction,
      reach: (self.reach > 0.0).then_some(self.reach),
      strength: if self.key.is_some() { self.strength } else { 0.0 },
    }
  }

  /// Moves `current` towards `target` by `rate` times the gap, capped at half (`IGame_Persistent::GrassBenderToValue`),
  /// and returns the target once within a step of it.
  fn ease(current: f32, target: f32, rate: f32) -> f32 {
    let gap: f32 = (current - target).abs();
    let moved: f32 = rate * gap.min(0.5);

    if gap - moved <= 0.0 {
      target
    } else if current < target {
      current + moved
    } else {
      current - moved
    }
  }
}
