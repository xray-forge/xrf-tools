use xrf_renderer_contract::{RenderLightLevel, RenderLighting, RenderViewOptions};
use xrf_renderer_core::{
  FrameGraph, GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, StorageValue,
};

use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::weather::sun_shafts::sun_shafts_draw::SunShaftsDraw;
use crate::feature::weather::sun_shafts::sun_shafts_parameters::SunShaftsParameters;
use crate::feature::weather::sun_shafts::sun_shafts_pass::SunShaftsPass;
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;
use crate::feature::weather::volumetric::froxels::froxels::Froxels;
use crate::feature::weather::volumetric::volumetric_shafts::VolumetricShafts;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::targets::view_targets::ViewTargets;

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
  /// lights' shafts or the froxels (`shafts`); nothing where none of them is drawn. Answers the target the frame draws
  /// into after them: the last frame's scene where the view keeps it, this frame's left as it stands for the next.
  ///
  /// At the authored levels the composite reads the scene and writes every pixel into that target, or into one of its
  /// own, the shafts added to the frame's display values. Elsewhere it adds to the frame in place, copied first into
  /// the last frame's target where there is one.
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
  ) -> GraphTexture {
    let next_scene: Option<GraphTexture> = handles.previous.map(|previous| previous.scene);
    let is_shafted: bool = self.is_shafted && !is_froxeled;

    if !(is_shafted || volumetric_lights.is_some() || froxels.is_some()) {
      return Self::add_carry_over(graph, handles.scene, next_scene);
    }

    let (width, height) = handles.size;
    let no_froxels: GraphTexture = bindings.import_view(&mut *graph, "froxels none", &passes.stand_ins.volume);
    let Froxels {
      uniform: froxel_uniform,
      integrated: froxel_integrated,
    } = froxels.unwrap_or_else(|| Froxels {
      uniform: runtime.push_uniform(&FroxelUniform::default()),
      integrated: no_froxels,
    });
    let march: SunShaftsParameters<'_> = SunShaftsParameters {
      depth_target: handles.depth,
      sun_maps: lit.sun_maps,
      shadows: lit.shadows,
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      shafts: handles.nothing,
      volumetric_lights: handles.nothing,
      scene_before: handles.nothing,
      froxels: froxel_uniform,
      froxel_integrated: no_froxels,
      froxel_sampler: passes.weather.froxels.get_sampler(),
    };
    let mut parameters: SunShaftsParameters<'_> = SunShaftsParameters {
      volumetric_lights: volumetric_lights.unwrap_or(handles.nothing),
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

    let (draw, load): (SunShaftsDraw, wgpu::LoadOp<wgpu::Color>) = if self.is_display_added {
      parameters.scene_before = handles.scene;

      (SunShaftsDraw::Over, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT))
    } else {
      (SunShaftsDraw::Added, wgpu::LoadOp::Load)
    };
    let scene: GraphTexture = if self.is_display_added {
      next_scene.unwrap_or_else(|| {
        graph.create_texture(GraphTextureDescriptor::new_2d(
          "scene",
          width,
          height,
          ViewTargets::SCENE,
        ))
      })
    } else {
      Self::add_carry_over(&mut *graph, handles.scene, next_scene)
    };

    graph
      .add_raster_pass("sun shafts")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(scene, load))
      .color(GraphColorAttachment::new(handles.high, wgpu::LoadOp::Load))
      .record(move |context| passes.weather.sun_shafts.record(context, view, &parameters, draw));

    scene
  }

  /// Copies the `scene` into the target the frame draws into next, where one is given, and answers the one it does.
  fn add_carry_over(graph: &mut FrameGraph<'_>, scene: GraphTexture, next_scene: Option<GraphTexture>) -> GraphTexture {
    let Some(next) = next_scene else {
      return scene;
    };

    add_texture_copy(graph, "scene carry over", scene, next);

    next
  }
}

impl ViewFeature for SunShaftsFeature {}
