use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderGrassSlot;
use xrf_renderer_core::{AccelerationStructureBinding, GraphTexture, PassParameters, StorageArray, UniformBinding};

use crate::feature::lighting::lights::lights_uniform::LightsUniform;
use crate::feature::lighting::lights::records::light_record::LightRecord;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::scene::grass::trace::trace_grass_uniform::TraceGrassUniform;
use crate::scene::level::grass::grass_model_record::GrassModelRecord;
use crate::scene::static_scene::item::static_place::StaticPlace;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::trace::static_trace_instance::StaticTraceInstance;
use crate::scene::static_scene::trace::static_trace_record::StaticTraceRecord;

/// Bindings of a pass that traces rays against the level's static geometry (`StaticTrace`): the acceleration structure
/// and its records, the lights and shadows that light a hit, and the grass that covers a terrain hit.
///
/// The bindless textures that shade a hit are in the texture cache's own group.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct TraceParameters<'a> {
  #[acceleration_structure]
  pub trace_scene: AccelerationStructureBinding<'a>,
  #[storage]
  pub trace_instances: StorageArray<StaticTraceInstance>,
  #[storage]
  pub trace_records: StorageArray<StaticTraceRecord>,
  #[storage]
  pub trace_places: StorageArray<StaticPlace>,
  #[storage]
  pub trace_baked_words: StorageArray<u32>,
  #[storage]
  pub trace_tree_words: StorageArray<u32>,
  #[storage]
  pub trace_model_words: StorageArray<u32>,
  #[storage]
  pub trace_indices: StorageArray<u32>,
  #[storage]
  pub trace_surfaces: StorageArray<StaticSurface>,
  #[storage]
  pub trace_lights: StorageArray<LightRecord>,
  #[uniform]
  pub trace_light_view: UniformBinding<LightsUniform>,
  #[texture(d2, depth)]
  pub trace_shadow_atlas: GraphTexture,
  #[texture(d2, depth)]
  pub trace_shadow_translucents: GraphTexture,
  #[sampler(comparison)]
  pub trace_shadow_sampler: &'a wgpu::Sampler,
  #[include]
  pub trace_sun_maps: SunShadowMapParameters,
  #[uniform]
  pub trace_sun_shadows: UniformBinding<ShadowUniform>,
  #[storage]
  pub trace_grass_grid: StorageArray<u32>,
  #[storage]
  pub trace_grass_slots: StorageArray<RenderGrassSlot>,
  #[storage]
  pub trace_grass_models: StorageArray<GrassModelRecord>,
  #[storage]
  pub trace_grass_colours: StorageArray<Vec4>,
  #[uniform]
  pub trace_grass: UniformBinding<TraceGrassUniform>,
  /// Grass cards the view stands near its eye, four words a triangle: its model with the texture widths per metre it
  /// spans, then each corner's coordinate (`shaders/grass/cards.wgsl`).
  #[storage]
  pub trace_grass_cards: StorageArray<u32>,
  /// Density word of each cut-out triangle, from its record's first, for the test of its holes (`StaticTraceDensity`).
  #[storage]
  pub trace_densities: StorageArray<u32>,
  /// Comparison sampler of the sun's cascades (`SunPass::get_compare`).
  #[sampler(comparison)]
  pub trace_sun_compare: &'a wgpu::Sampler,
}
