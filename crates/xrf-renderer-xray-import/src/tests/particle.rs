use std::f32::consts::FRAC_PI_2;

use xray_particles::{ParticleEffect, ParticleEffectFlags, ParticleEffectFrame};
use xrf_material::ParticleMaterial;
use xrf_math::glam::{Vec2, Vec3};
use xrf_math::{Vector2d, Vector3d};
use xrf_renderer_contract::{RenderParticleAlignment, RenderParticleSprite, RenderParticleTextureSheet};

use crate::particle::xray_particle_sprite_import::XrayParticleSpriteImport;

fn import(flags: u32, rotation: Option<Vector3d>) -> RenderParticleSprite {
  let effect: ParticleEffect = ParticleEffect {
    version: 1,
    name: String::from("described"),
    max_particles: 1,
    actions: Vec::new(),
    flags,
    frame: Some(ParticleEffectFrame {
      texture_size: Vector2d::new(0.25, 0.5),
      reserved: Vector2d::new(0.0, 0.0),
      frame_dimension_x: 4,
      frame_count: 8,
      frame_speed: 24.0,
    }),
    sprite: None,
    time_limit: None,
    collision: None,
    velocity_scale: Some(Vector3d::new(2.0, 3.0, 4.0)),
    description: None,
    rotation,
    editor_data: None,
  };

  XrayParticleSpriteImport::import(&effect, ParticleMaterial::default())
}

fn assert_lies(sprite: &RenderParticleSprite, top: Vec3, right: Option<Vec3>) {
  let RenderParticleAlignment::Velocity {
    still_top, still_right, ..
  } = sprite.alignment
  else {
    panic!("the sprite follows its path");
  };

  assert!(still_top.abs_diff_eq(top, 1e-6), "{still_top} against {top}");
  assert_eq!(still_right.is_some(), right.is_some());
  assert!(
    still_right
      .unwrap_or_default()
      .abs_diff_eq(right.unwrap_or_default(), 1e-6),
    "{still_right:?} against {right:?}"
  );
}

#[test]
fn leaves_out_the_values_an_effects_flags_do_not_ask_for() {
  assert_eq!(
    import(0, None),
    RenderParticleSprite {
      material: ParticleMaterial::default(),
      alignment: RenderParticleAlignment::Camera,
      velocity_scale: None,
      sheet: None,
    }
  );
}

#[test]
fn reads_the_values_an_effects_flags_ask_for() {
  assert_eq!(
    import(
      ParticleEffectFlags::FRAMED
        | ParticleEffectFlags::VELOCITY_SCALE
        | ParticleEffectFlags::ALIGN_TO_PATH
        | ParticleEffectFlags::FACE_ALIGN,
      Some(Vector3d::new(0.0, 0.0, 0.0))
    ),
    RenderParticleSprite {
      material: ParticleMaterial::default(),
      alignment: RenderParticleAlignment::Velocity {
        is_facing_velocity: true,
        still_top: Vec3::NEG_Z,
        still_right: None,
      },
      velocity_scale: Some(Vec2::new(2.0, 3.0)),
      sheet: Some(RenderParticleTextureSheet {
        columns: 4,
        frame_size: Vec2::new(0.25, 0.5),
      }),
    }
  );
}

// A turn about each axis alone, then about two, whose order counts; in the engine's space, whose `z` runs against the renderer's.
#[test]
fn lays_a_still_sprite_by_the_effects_rotation() {
  for (rotation, still_top, still_right, still_path) in [
    ((0.0, 0.0, 0.0), Vec3::NEG_Z, Vec3::X, Vec3::NEG_Z),
    ((FRAC_PI_2, 0.0, 0.0), Vec3::Y, Vec3::X, Vec3::NEG_Y),
    ((0.0, FRAC_PI_2, 0.0), Vec3::NEG_X, Vec3::NEG_Z, Vec3::X),
    ((0.0, 0.0, FRAC_PI_2), Vec3::NEG_Z, Vec3::NEG_Y, Vec3::NEG_Z),
    ((FRAC_PI_2, 0.0, FRAC_PI_2), Vec3::Y, Vec3::NEG_Z, Vec3::NEG_Y),
  ] {
    let rotation: Option<Vector3d> = Some(Vector3d::new(rotation.0, rotation.1, rotation.2));

    assert_lies(
      &import(
        ParticleEffectFlags::ALIGN_TO_PATH | ParticleEffectFlags::WORLD_ALIGN,
        rotation,
      ),
      still_top,
      Some(still_right),
    );
    assert_lies(&import(ParticleEffectFlags::ALIGN_TO_PATH, rotation), still_path, None);
  }

  assert_lies(&import(ParticleEffectFlags::ALIGN_TO_PATH, None), Vec3::Y, None);
}
