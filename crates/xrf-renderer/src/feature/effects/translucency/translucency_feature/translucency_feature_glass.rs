use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphBufferDescriptor, GraphDeclaration, GraphTexture,
  GraphTextureDescriptor, StorageArray, StorageArrayMut, StorageValue,
};

use crate::feature::effects::over_scene::add_over_scene;
use crate::feature::effects::translucency::glass::glass_copy_dispatch_parameters::GlassCopyDispatchParameters;
use crate::feature::effects::translucency::glass::glass_copy_parameters::GlassCopyParameters;
use crate::feature::effects::translucency::glass::glass_parameters::GlassParameters;
use crate::feature::effects::translucency::translucency_feature::TranslucencyFeature;
use crate::feature::effects::translucency::translucent_draw::TranslucentDraw;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::lighting_handles::LightingHandles;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::frame::targets::view_targets::ViewTargets;

impl TranslucencyFeature {
  /// Adds the refractive glass over the frame, refracting a copy taken just before it. Adds nothing where it does not
  /// draw.
  pub(crate) fn add_glass<'a>(
    &self,
    GraphDeclaration { graph, runtime, .. }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    draw: &TranslucentDraw<'a>,
    sky: SkyParameters<'a>,
    lit: LightingHandles<'a>,
  ) {
    let TranslucentDraw {
      view,
      textures,
      handles,
      layouts,
      args,
      ..
    } = *draw;
    let Some(glass) = self.glass else {
      return;
    };
    let parameters: GlassParameters<'a> = GlassParameters {
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      material_lut: lit.material_lut,
      lut_sampler: lit.lut_sampler,
      sun_maps: lit.sun_maps,
      shadows: lit.shadows,
      shadow_compare: lit.shadow_compare,
      glass: runtime.push_uniform(&glass),
      glass_scene: Self::add_glass_copy(graph, passes, draw),
      scene_sampler: passes.effects.glass.get_scene_sampler(),
      depth_target: handles.depth,
    };

    args
      .declare(StaticDraws::declare_layouts(
        add_over_scene(graph, handles, "glass"),
        &layouts,
      ))
      .parameters(&parameters)
      .parameters(&sky)
      .record(move |context| {
        let args: Vec<&wgpu::Buffer> = args.resolve(context);

        passes.effects.glass.record(
          context,
          StaticLayoutBindings::new(view, &layouts, textures),
          &parameters,
          &sky,
          &args,
        );
      });
  }

  /// Copies the frame for the glass to refract and returns the copy. The GPU sizes the dispatch, to nothing where the
  /// cull lists no glass, early or late.
  fn add_glass_copy<'a>(
    graph: &mut FrameGraph<'a>,
    passes: LevelPasses<'a>,
    TranslucentDraw { handles, args, .. }: &TranslucentDraw<'a>,
  ) -> GraphTexture {
    let (width, height) = handles.size;
    let copy: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "glass scene",
      width,
      height,
      ViewTargets::SCENE,
    ));
    let dispatch: GraphBuffer = graph.create_buffer(GraphBufferDescriptor::new("glass copy dispatch", 12));
    let counted: GlassCopyDispatchParameters = GlassCopyDispatchParameters {
      early: StorageArray::new(args.get_early()),
      late: StorageArray::new(args.get_late().unwrap_or(args.get_early())),
      scene: handles.scene,
      dispatch: StorageArrayMut::new(dispatch),
    };
    let copied: GlassCopyParameters = GlassCopyParameters {
      scene: handles.scene,
      copied: copy,
    };

    // The sizing pass writes the whole dispatch; the clear lets the graph see it written before that pass reads it.
    graph
      .add_encoder_pass("glass copy dispatch clear")
      .buffer(dispatch, GraphBufferAccess::CopyDestination)
      .record(move |context| {
        let dispatch: &wgpu::Buffer = context.get_buffer(dispatch);

        context.get_encoder().clear_buffer(dispatch, 0, None);
      });
    graph
      .add_compute_pass("glass copy dispatch")
      .parameters(&counted)
      .record(move |context| passes.effects.glass.record_copy_dispatch(context, &counted));
    graph
      .add_compute_pass("glass copy")
      .parameters(&copied)
      .buffer(dispatch, GraphBufferAccess::Indirect)
      .record(move |context| {
        let dispatch: &wgpu::Buffer = context.get_buffer(dispatch);

        passes.effects.glass.record_copy(context, &copied, dispatch);
      });

    copy
  }
}
