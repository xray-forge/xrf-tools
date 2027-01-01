use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderParticle, RenderParticleSprite};

use crate::scene::level::particles::particle_surface::ParticleSurface;

/// Effect of a level that a view may see, with its particles and how they draw.
#[derive(Clone, Copy)]
pub struct ParticleEffectDraw<'a> {
  pub particles: &'a [RenderParticle],
  pub sprite: &'a RenderParticleSprite,
  pub surface: &'a ParticleSurface,
  pub surface_index: u32,
  /// Sphere around the particles: the middle, then the radius.
  pub sphere: Vec4,
  /// Whether it is seen through the first-person lens instead of the camera's own.
  pub is_first_person: bool,
}
