use xrf_renderer_core::GraphTexture;

use crate::feature::scene::statics::cull::shadow_cull_handles::ShadowCullHandles;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::view::record::lighting_handles::LightingHandles;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::view_binding::ViewBinding;

/// What every phase of a view's frame records against: the passes, the view's binding and the texture group its
/// surfaces sample, the view's targets and static scene as the graph holds them, the cull's parameters the views of
/// its own cull by, the lists its shadow views' cull fills, the lighting every lit pass binds, the weather's sky, and
/// what is read where no reflection is traced.
#[derive(Clone, Copy)]
pub(crate) struct ViewRecord<'a> {
  pub passes: LevelPasses<'a>,
  pub view: &'a ViewBinding,
  pub textures: &'a wgpu::BindGroup,
  pub handles: ViewTargetHandles,
  pub statics: StaticSceneHandles,
  pub cull: &'a StaticCullUniform,
  /// Every shadow view's visible list and draw arguments this frame (`ShadowCulls`), which their draws read.
  pub shadow_culls: ShadowCullHandles,
  pub lit: LightingHandles<'a>,
  /// What every pass drawing or reflecting the weather's sky binds (`SkyFeature::import`), none before the sky is
  /// prepared.
  pub sky: Option<SkyParameters<'a>>,
  /// No traced reflections.
  pub untraced: GraphTexture,
}
