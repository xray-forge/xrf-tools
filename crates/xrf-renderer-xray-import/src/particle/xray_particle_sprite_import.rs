use std::f32::consts::FRAC_PI_2;

use xray_particles::{ParticleEffect, ParticleEffectFlags};
use xrf_material::ParticleMaterial;
use xrf_math::glam::{Mat3, Vec2, Vec3};
use xrf_renderer_contract::{RenderParticleAlignment, RenderParticleSprite, RenderParticleTextureSheet};
use xrf_visual::EngineSpace;

/// Imports the sprite of a particle effect, as `CParticleEffect::Render` turns, stretches and frames it.
pub struct XrayParticleSpriteImport;

impl XrayParticleSpriteImport {
  /// Rotation of an effect that gives none, `m_APDefaultRotation`.
  const DEFAULT_ROTATION: Vec3 = Vec3::new(-FRAC_PI_2, 0.0, 0.0);

  /// Returns the sprite of `effect`, whose flags decide which of its values are used, drawn with `material`.
  pub fn import(effect: &ParticleEffect, material: ParticleMaterial) -> RenderParticleSprite {
    let flags: ParticleEffectFlags = ParticleEffectFlags(effect.flags);

    // todo: Import `CULLING` and `CULL_CCW`, by which the engine draws one side of a sprite, once the renderer culls.
    RenderParticleSprite {
      material,
      alignment: if flags.is(ParticleEffectFlags::ALIGN_TO_PATH) {
        Self::import_path_alignment(effect, flags)
      } else {
        RenderParticleAlignment::Camera
      },
      velocity_scale: effect
        .velocity_scale
        .as_ref()
        .filter(|_| flags.is(ParticleEffectFlags::VELOCITY_SCALE))
        .map(|scale| Vec2::new(scale.x, scale.y)),
      sheet: effect
        .frame
        .as_ref()
        .filter(|_| flags.is(ParticleEffectFlags::FRAMED))
        .map(|frame| RenderParticleTextureSheet {
          columns: frame.frame_dimension_x.max(1),
          frame_size: Vec2::from(frame.texture_size),
        }),
    }
  }

  /// Returns the alignment of an effect whose sprites follow their paths.
  ///
  /// Its rotation lays a particle that stands still: by all of its angles with `WORLD_ALIGN`, and otherwise by the
  /// direction that its first two point in.
  fn import_path_alignment(effect: &ParticleEffect, flags: ParticleEffectFlags) -> RenderParticleAlignment {
    let rotation: Vec3 = effect.rotation.as_ref().map_or(Self::DEFAULT_ROTATION, Vec3::from);
    let is_facing_velocity: bool = flags.is(ParticleEffectFlags::FACE_ALIGN);

    if flags.is(ParticleEffectFlags::WORLD_ALIGN) {
      let turned: Mat3 = Self::turn(rotation);

      RenderParticleAlignment::Velocity {
        is_facing_velocity,
        still_top: EngineSpace::mirror(turned.z_axis),
        still_right: Some(EngineSpace::mirror(turned.x_axis)),
      }
    } else {
      RenderParticleAlignment::Velocity {
        is_facing_velocity,
        still_top: EngineSpace::mirror(Self::point(-rotation.y, -rotation.x)),
        still_right: None,
      }
    }
  }

  /// Returns the axes of `Fmatrix::setXYZ`, which is `setHPB(y, x, z)`.
  fn turn(angles: Vec3) -> Mat3 {
    let (sh, ch) = angles.y.sin_cos();
    let (sp, cp) = angles.x.sin_cos();
    let (sb, cb) = angles.z.sin_cos();
    let (cc, cs, sc, ss) = (ch * cb, ch * sb, sh * cb, sh * sb);

    Mat3::from_cols(
      Vec3::new(cc - sp * ss, -cp * sb, sp * cs + sc),
      Vec3::new(sp * sc + cs, cp * cb, ss - sp * cc),
      Vec3::new(-cp * sh, sp, cp * ch),
    )
  }

  /// Returns the direction of a heading and pitch (`Fvector::setHP`).
  fn point(heading: f32, pitch: f32) -> Vec3 {
    let (sh, ch) = heading.sin_cos();
    let (sp, cp) = pitch.sin_cos();

    Vec3::new(-cp * sh, sp, cp * ch)
  }
}
