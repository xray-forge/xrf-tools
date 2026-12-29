use xrf_renderer_core::GraphTexture;

use crate::feature::scene::statics::cull::shadow_cull_handles::ShadowCullHandles;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::lighting_handles::LightingHandles;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Shared inputs of every phase that records a view's frame.
#[derive(Clone, Copy)]
pub(crate) struct ViewRecord<'a> {
  pub passes: LevelPasses<'a>,
  pub view: &'a ViewBinding,
  pub textures: &'a wgpu::BindGroup,
  pub handles: ViewTargetHandles,
  pub statics: StaticSceneHandles,
  pub cull: &'a StaticCullUniform,
  /// Visible list and draw arguments of every shadow view this frame (`ShadowCulls`).
  pub shadow_culls: ShadowCullHandles,
  pub lit: LightingHandles<'a>,
  /// Bindings of the weather's sky (`SkyFeature::import`), or `None` before the sky is prepared.
  pub sky: Option<SkyParameters<'a>>,
  /// Stand-in read where no reflection is traced.
  pub untraced: GraphTexture,
}

impl ViewRecord<'_> {
  /// Returns the record with `scene` as the target its passes read and draw as the scene.
  pub(crate) fn with_scene(self, scene: GraphTexture) -> Self {
    Self {
      handles: ViewTargetHandles { scene, ..self.handles },
      ..self
    }
  }
}
