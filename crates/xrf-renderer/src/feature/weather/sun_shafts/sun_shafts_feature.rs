use xrf_renderer_core::{GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, StorageValue};

use crate::contract::feature::lighting::model::render_light_level::RenderLightLevel;
use crate::contract::view::render_view_options::RenderViewOptions;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::sun_shafts::sun_shafts_parameters::SunShaftsParameters;
use crate::feature::weather::sun_shafts::sun_shafts_pass::{SunShaftsDraw, SunShaftsPass};
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;
use crate::feature::weather::volumetric::froxels::froxels::Froxels;
use crate::feature::weather::volumetric::volumetric_shafts::VolumetricShafts;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::targets::view_targets::ViewTargets;
use crate::lighting::weather::render_lighting::RenderLighting;
use crate::scene::level::view::record::view_record::ViewRecord;

/// The sun's shafts, marched at half size through its shadow while the weather shafts it, and the composite that adds
/// them, the shadowed lights' shafts or the froxel volume's froxels in their place over the scene and its high part.
#[derive(Default)]
pub(crate) struct SunShaftsFeature {
  /// Whether the sun's shafts are marched this frame: a lit view showing them, the weather shafting the sun, and its
  /// cascades drawn.
  is_shafted: bool,
  /// Whether they, the lights' shafts and the froxels' gathered light are added to the frame's display values as the
  /// engine adds its shafts, at the authored levels of linear lighting (`SunShaftsDraw::Over`), rather than added as
  /// light; the lights' shafts and the froxels gather display values there (`volumetric_lights`, `froxel_inject`).
  is_display_added: bool,
}

impl SunShaftsFeature {
  /// Takes this frame's shafts.
  pub(crate) fn prepare(&mut self, options: &RenderViewOptions, lighting: &RenderLighting) {
    self.is_shafted = options.mode.is_lit
      && options.show.is_sun_shafted
      && lighting.get_sun_shafts(&options.features.sun_shafts) > 0.0
      && options.features.shadows.get_cascade_count() > 0;
    self.is_display_added = options.is_light_linear() && options.features.light_level == RenderLightLevel::Authored;
  }

  /// Adds the sun's shafts marched, unless the froxels draw in their place, and the composite of them with the shadowed
  /// lights' shafts or the froxels (`shafts`); nothing where none of them is drawn. At the authored levels the
  /// composite writes the frame over from a copy of it, the shafts added to its display values: the frame as the
  /// reflections copied it for the next frame (`copied`), which stands as the composite finds it, or one of its own.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      handles,
      lit,
      ..
    }: ViewRecord<'a>,
    VolumetricShafts {
      volumetric_lights,
      is_froxeled,
      froxels,
    }: VolumetricShafts,
    copied: Option<GraphTexture>,
  ) {
    let is_shafted: bool = self.is_shafted && !is_froxeled;

    if !(is_shafted || volumetric_lights.is_some() || froxels.is_some()) {
      return;
    }

    let (width, height) = handles.size;
    let empty: GraphTexture =
      bindings.import_view(&mut *graph, "sun shafts none", passes.tracing.reflections.get_empty());
    let no_froxels: GraphTexture =
      bindings.import_view(&mut *graph, "froxels none", passes.weather.froxels.get_empty());
    let Froxels {
      uniform: froxel_uniform,
      integrated: froxel_integrated,
    } = froxels.unwrap_or_else(|| Froxels {
      uniform: runtime.push_uniform(&FroxelUniform::default()),
      integrated: no_froxels,
    });
    let march: SunShaftsParameters<'_> = SunShaftsParameters {
      depth_target: handles.depth,
      shadow_maps: lit.sun_maps.get_near(),
      far_shadow_maps: lit.sun_maps.get_far(),
      frame_shadow_maps: lit.sun_maps.get_frame(),
      shadows: lit.shadows,
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      shafts: empty,
      volumetric_lights: empty,
      scene_before: empty,
      froxels: froxel_uniform,
      froxel_integrated: no_froxels,
      froxel_sampler: passes.weather.froxels.get_sampler(),
    };
    let mut parameters: SunShaftsParameters<'_> = SunShaftsParameters {
      volumetric_lights: volumetric_lights.unwrap_or(empty),
      froxel_integrated,
      ..march
    };

    if is_shafted {
      let marched: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
        "sun shafts marched",
        width.div_ceil(2),
        height.div_ceil(2),
        SunShaftsPass::MARCHED,
      ));

      parameters.shafts = marched;
      graph
        .add_raster_pass("sun shafts march")
        .parameters(&march)
        .color(GraphColorAttachment::new(
          marched,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(move |context| {
          passes
            .weather
            .sun_shafts
            .record(context, view, &march, SunShaftsDraw::March);
        });
    }

    // At the authored levels the sun's shafts, the lights' and the froxels' gathered light join the frame's display
    // values, which the composite reads off a copy of the frame as it stands and writes over it.
    let draw: SunShaftsDraw = if self.is_display_added {
      parameters.scene_before = copied.unwrap_or_else(|| {
        let before: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
          "sun shafts frame",
          width,
          height,
          ViewTargets::SCENE,
        ));

        add_texture_copy(&mut *graph, "sun shafts frame copy", handles.scene, before);

        before
      });

      SunShaftsDraw::Over
    } else {
      SunShaftsDraw::Added
    };

    graph
      .add_raster_pass("sun shafts")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(handles.scene, wgpu::LoadOp::Load))
      .color(GraphColorAttachment::new(handles.high, wgpu::LoadOp::Load))
      .record(move |context| passes.weather.sun_shafts.record(context, view, &parameters, draw));
  }
}

impl ViewFeature for SunShaftsFeature {
  fn release(&mut self) {}
}
