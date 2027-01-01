use std::f32::consts::FRAC_PI_2;

use xray_particles::{ParticleEffect, ParticleEffectFlags};
use xrf_math::glam::{Vec2, Vec3};

use crate::sprite::particle_alignment::ParticleAlignment;
use crate::sprite::particle_texture_sheet::ParticleTextureSheet;

/// Drawing properties of an effect's sprites.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleSpriteProperties {
  pub alignment: ParticleAlignment,
  /// Growth of a sprite's half width and half height, in metres for each metre a second of its speed, or `None` where
  /// speed does not stretch it.
  pub velocity_scale: Option<Vec2>,
  /// Frames of the texture, or `None` where a sprite shows the whole of it.
  pub sheet: Option<ParticleTextureSheet>,
}

impl ParticleSpriteProperties {
  /// Rotation of an effect that gives none, `m_APDefaultRotation`.
  const DEFAULT_ROTATION: Vec3 = Vec3::new(-FRAC_PI_2, 0.0, 0.0);

  /// Reads the properties of `definition`, whose flags decide which of its values are used.
  pub(crate) fn of(definition: &ParticleEffect) -> Self {
    let flags: ParticleEffectFlags = ParticleEffectFlags(definition.flags);

    Self {
      alignment: if flags.is(ParticleEffectFlags::ALIGN_TO_PATH) {
        ParticleAlignment::Velocity {
          is_facing_velocity: flags.is(ParticleEffectFlags::FACE_ALIGN),
          is_still_fixed: flags.is(ParticleEffectFlags::WORLD_ALIGN),
          rotation: definition.rotation.as_ref().map_or(Self::DEFAULT_ROTATION, Vec3::from),
        }
      } else {
        ParticleAlignment::Camera
      },
      velocity_scale: definition
        .velocity_scale
        .as_ref()
        .filter(|_| flags.is(ParticleEffectFlags::VELOCITY_SCALE))
        .map(|scale| Vec2::new(scale.x, scale.y)),
      sheet: definition
        .frame
        .as_ref()
        .filter(|_| flags.is(ParticleEffectFlags::FRAMED))
        .map(|frame| ParticleTextureSheet {
          columns: frame.frame_dimension_x.max(1),
          frame_size: Vec2::from(frame.texture_size),
        }),
    }
  }
}
