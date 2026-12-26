use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::{GraphTexture, StorageValue};

use crate::feature::effects::translucency::translucency_parameters::TranslucencyParameters;
use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::view::record::lighting_handles::LightingHandles;
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Inputs of the translucent surfaces' passes in a frame: the view and the bindless textures, the targets, the static
/// scene's handles, the camera's layout draws and draw arguments (the early phase's, and the late phase's where
/// occlusion culls), and the parameters they all bind.
#[derive(Clone, Copy)]
pub(crate) struct TranslucentDraw<'a> {
  pub view: &'a ViewBinding,
  pub textures: &'a wgpu::BindGroup,
  pub handles: ViewTargetHandles,
  pub statics: StaticSceneHandles,
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
  pub args: StaticDrawArgs,
  pub translucency: TranslucencyParameters<'a>,
}

impl<'a> TranslucentDraw<'a> {
  /// Creates the draws of a frame's `record` from the cull's argument buffers `args`, over the copied
  /// `scene_behind`.
  pub(crate) fn new(record: ViewRecord<'a>, args: StaticDrawArgs, scene_behind: GraphTexture) -> Self {
    let lit: LightingHandles<'a> = record.lit;

    Self {
      view: record.view,
      textures: record.textures,
      handles: record.handles,
      statics: record.statics,
      layouts: record.statics.get_camera_draws().layouts,
      args,
      translucency: TranslucencyParameters {
        lighting: lit.lighting,
        exposure: StorageValue::new(lit.exposure),
        material_lut: lit.material_lut,
        lut_sampler: lit.lut_sampler,
        sun_maps: lit.sun_maps,
        shadows: lit.shadows,
        shadow_compare: lit.shadow_compare,
        scene_behind,
      },
    }
  }
}
