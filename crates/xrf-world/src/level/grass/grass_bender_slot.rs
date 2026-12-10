use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderGrassBender;

use crate::host::object::world_host_grass_shot::WorldHostGrassShot;
use crate::level::grass::grass_bender_animation::GrassBenderAnimation;

/// One of the level's grass bender slots, as `IGame_Persistent::grass_data` holds each, in renderer space. A free slot
/// holds no key and bends nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GrassBenderSlot {
  /// The creature's or the weapon's key it bends for, none while free.
  pub key: Option<u64>,
  pub animation: GrassBenderAnimation,
  pub position: Vec3,
  /// The way it pushes, none for every way.
  pub direction: Option<Vec3>,
  /// Metres its bend grows to, under nought for the settings' radius and nought while free (`radius`).
  pub radius: f32,
  /// Metres it bends to this frame, under nought for the settings' radius (`radius_curr`).
  pub reach: f32,
  /// How hard it bends this frame and the strength it moves to (`str`, `str_target`).
  pub strength: f32,
  pub target: f32,
  /// Seconds its growth has run, times its speed (`time`).
  pub time: f32,
  /// How fast its strength falls and rises, and its radius grows (`fade`, `speed`).
  pub fade: f32,
  pub speed: f32,
}

impl GrassBenderSlot {
  /// A creature's bender at `position`, bending by the settings' radius at no strength yet, easing to full strength.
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

  /// A shot's bender pushing along it over `radius` metres towards strength `target`, just begun, as
  /// `IGame_Persistent::GrassBendersAddShot` sets it: a fade of three and a speed of twenty.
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

  /// The same bender `step` seconds on, freed once an explosion has faded out.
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

  /// The bender as the grass draw bends by it; a free slot bends nothing.
  pub(crate) fn to_render_bender(self) -> RenderGrassBender {
    RenderGrassBender {
      position: self.position,
      direction: self.direction,
      reach: (self.reach > 0.0).then_some(self.reach),
      strength: if self.key.is_some() { self.strength } else { 0.0 },
    }
  }

  /// `current` moved towards `target` by `rate`, eased to at most half the gap a second
  /// (`IGame_Persistent::GrassBenderToValue`), settling on the target once within a step of it.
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
