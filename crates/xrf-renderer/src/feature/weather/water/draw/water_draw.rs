use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::GraphTexture;

use crate::feature::scene::pyramid::depth_pyramid_pass::DepthPyramidPass;
use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::tracing::ray_guides::ray_guides::RayGuides;
use crate::feature::tracing::scene_trace::scene_trace_pass::SceneTracePass;
use crate::feature::view::record::lighting_handles::LightingHandles;
use crate::feature::weather::water::draw::traced_water::TracedWater;
use crate::feature::weather::water::water_feature::WaterFeature;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// What a frame's water is drawn from: the view's targets as its graph imported them, the frame copied as it stood
/// before the water where the resolve copied it, what the static draws bind, the frame's lighting, both skies, the
/// view's water, and the scene pass its reflection's rays are left to, with what it traces by where the device traces
/// rays: the sky's group, the level's trace and the texture cache's group.
pub(crate) struct WaterDraw<'a> {
  pub targets: ViewTargetHandles,
  /// The frame as it stood before the water where the resolve copied it for its own readers, which the refractive water
  /// refracts and reflects; none where the refractive water copies it itself, and for the engine's.
  pub before_water: Option<GraphTexture>,
  pub view: &'a ViewBinding,
  pub textures: &'a wgpu::BindGroup,
  /// Each layout's draws of the camera's visible list.
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
  /// The cull's argument buffers, each drawn from.
  pub args: StaticDrawArgs,
  pub lit: LightingHandles<'a>,
  pub skies: [&'a wgpu::TextureView; 2],
  pub sky_sampler: &'a wgpu::Sampler,
  pub water: &'a WaterFeature,
  /// What reduces the frame's depth into the pyramid the reflection's rays walk over.
  pub depth_pyramid: &'a DepthPyramidPass,
  /// The screen-space reflections' pyramid where every kind drew before it was reduced, so it holds the frame's depth
  /// as the water finds it and the reflection walks it in place of its own.
  pub reflections_pyramid: Option<&'a DepthPyramid>,
  pub scene_trace: &'a SceneTracePass,
  pub traced: Option<TracedWater<'a>>,
  /// The refractive drops' rings, which the refractive water ripples by; a texel of nothing without them.
  pub rings: GraphTexture,
  /// How much of the sun reaches each pixel, as the sun pass found it, where the refractive water's sun shines on its
  /// bottom.
  pub sun_seen: GraphTexture,
  /// The guides ray reconstruction reads, which the refractive water writes where it draws; none where it does not
  /// reconstruct.
  pub guides: Option<RayGuides>,
}
