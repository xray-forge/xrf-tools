use xray_particles::{ParticleEffect, ParticleEffectFlags, ParticleEffectFrame};
use xrf_math::glam::{Vec2, Vec3};
use xrf_math::{Vector2d, Vector3d};

use crate::sprite::particle_alignment::ParticleAlignment;
use crate::sprite::particle_sprite_properties::ParticleSpriteProperties;
use crate::sprite::particle_texture_sheet::ParticleTextureSheet;
use crate::tests::fixtures::effect;

fn described(flags: u32) -> ParticleEffect {
  ParticleEffect {
    flags,
    frame: Some(ParticleEffectFrame {
      texture_size: Vector2d::new(0.25, 0.5),
      reserved: Vector2d::new(0.0, 0.0),
      frame_dimension_x: 4,
      frame_count: 8,
      frame_speed: 24.0,
    }),
    rotation: Some(Vector3d::new(0.1, 0.2, 0.3)),
    velocity_scale: Some(Vector3d::new(2.0, 3.0, 4.0)),
    ..effect("described", 1, Vec::new())
  }
}

#[test]
fn leaves_out_the_values_an_effects_flags_do_not_ask_for() {
  assert_eq!(
    ParticleSpriteProperties::of(&described(0)),
    ParticleSpriteProperties {
      alignment: ParticleAlignment::Camera,
      velocity_scale: None,
      sheet: None,
    }
  );
}

#[test]
fn reads_the_values_an_effects_flags_ask_for() {
  let flags: u32 = ParticleEffectFlags::FRAMED
    | ParticleEffectFlags::VELOCITY_SCALE
    | ParticleEffectFlags::ALIGN_TO_PATH
    | ParticleEffectFlags::FACE_ALIGN;

  assert_eq!(
    ParticleSpriteProperties::of(&described(flags)),
    ParticleSpriteProperties {
      alignment: ParticleAlignment::Velocity {
        is_facing_velocity: true,
        is_still_fixed: false,
        rotation: Vec3::new(0.1, 0.2, 0.3),
      },
      velocity_scale: Some(Vec2::new(2.0, 3.0)),
      sheet: Some(ParticleTextureSheet {
        columns: 4,
        frame_size: Vec2::new(0.25, 0.5),
      }),
    }
  );
}
