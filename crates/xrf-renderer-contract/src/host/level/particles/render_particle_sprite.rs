use xrf_material::ParticleMaterial;
use xrf_math::glam::Vec2;

use crate::host::level::particles::render_particle_alignment::RenderParticleAlignment;
use crate::host::level::particles::render_particle_texture_sheet::RenderParticleTextureSheet;

/// Sprite that every particle of an effect is drawn with.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderParticleSprite {
  pub material: ParticleMaterial,
  pub alignment: RenderParticleAlignment,
  /// Growth of the sprite's half width and half height, in metres for each metre a second of its speed, or `None` where
  /// speed does not stretch it.
  pub velocity_scale: Option<Vec2>,
  /// Frames of its textures, or `None` where it shows the whole of them.
  pub sheet: Option<RenderParticleTextureSheet>,
}
