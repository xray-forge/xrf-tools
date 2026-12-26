use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::GraphTexture;

use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::tracing::ray_guides::ray_guides::RayGuides;
use crate::feature::tracing::scene_trace::scene_trace_pass::SceneTracePass;
use crate::feature::view::record::lighting_handles::LightingHandles;
use crate::feature::weather::water::draw::traced_water::TracedWater;
use crate::feature::weather::water::water_feature::WaterFeature;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Everything a frame's water is drawn from.
///
/// The view's targets, the static draws, the lighting, both skies and the view's water. For the reflection it also
/// holds the scene trace pass, and the sky and geometry to trace on a device with ray tracing.
pub(crate) struct WaterDraw<'a> {
  pub targets: ViewTargetHandles,
  /// Copy of the frame before the water, which the refractive water refracts and reflects. None for the engine's water,
  /// and when the refractive water has to copy the frame itself.
  pub before_water: Option<GraphTexture>,
  pub view: &'a ViewBinding,
  pub textures: &'a wgpu::BindGroup,
  /// Draws of the camera's visible list, by vertex layout.
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
  /// Argument buffers of the cull.
  pub args: StaticDrawArgs,
  pub lit: LightingHandles<'a>,
  pub skies: [&'a wgpu::TextureView; 2],
  pub sky_sampler: &'a wgpu::Sampler,
  pub water: &'a WaterFeature,
  /// Pyramid of the nearest depth, reduced after every opaque draw, which the reflection's rays walk. None when the
  /// water does not reflect.
  pub nearest_depth: Option<GraphTexture>,
  pub scene_trace: &'a SceneTracePass,
  pub traced: Option<TracedWater<'a>>,
  /// Rings of the refractive drops, which ripple the refractive water; an empty texture without them.
  pub rings: GraphTexture,
  /// Visibility of the sun at each pixel from the sun pass, by which the refractive water lights its bottom.
  pub sun_seen: GraphTexture,
  /// Guides of ray reconstruction, which the refractive water overwrites where it is drawn. None without ray
  /// reconstruction.
  pub guides: Option<RayGuides>,
}
