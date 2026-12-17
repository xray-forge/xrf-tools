use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, StorageValue, UniformBinding};

use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::scene::level::particles::particle_surface_record::ParticleSurfaceRecord;
use crate::scene::level::particles::particle_vertex::ParticleVertex;

/// What the particle draws read: the quads' corners, the effects' surfaces, the frame's lighting and exposure and the
/// sun's shadow cascades, which light the sprites covering the scene, and the scene's depth, which they fade against.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct ParticleParameters<'a> {
  #[storage]
  pub vertices: StorageArray<ParticleVertex>,
  #[storage]
  pub surfaces: StorageArray<ParticleSurfaceRecord>,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[storage]
  pub exposure: StorageValue<ExposureState>,
  #[include]
  pub sun_maps: SunShadowMapParameters,
  #[uniform]
  pub shadows: UniformBinding<ShadowUniform>,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[sampler(filtering)]
  pub clamped_sampler: &'a wgpu::Sampler,
}
