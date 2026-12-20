use xrf_math::glam::Vec4;
use xrf_renderer_contract::RenderViewOptions;
use xrf_renderer_core::{
  GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, GraphTexture, GraphTextureDescriptor, StorageArray,
  UniformBinding,
};

use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_frame_end::ViewFrameEnd;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::volumetric::froxels::froxel_inject_parameters::FroxelInjectParameters;
use crate::feature::weather::volumetric::froxels::froxel_integrate_parameters::FroxelIntegrateParameters;
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;
use crate::feature::weather::volumetric::froxels::froxel_volume::FroxelVolume;
use crate::feature::weather::volumetric::froxels::froxels::Froxels;
use crate::feature::weather::volumetric::volumetric_lights::volumetric_light_parameters::VolumetricLightParameters;
use crate::feature::weather::volumetric::volumetric_lights::volumetric_light_pass::VolumetricLightPass;
use crate::feature::weather::volumetric::volumetric_shafts::VolumetricShafts;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// The volumetric lighting: the froxels, a grid along the view filled over its history and integrated, in
/// place of the sun's and the lights' shafts; or the shadowed lights' shafts (`accum_volumetric`) the sun shafts'
/// composite adds.
#[derive(Default)]
pub(crate) struct VolumetricFeature {
  /// What the froxels read this frame, while they draw.
  uniform: Option<FroxelUniform>,
  froxels: Option<FroxelVolume>,
}

impl VolumetricFeature {
  /// The golden ratio's fraction, 0.618..., in 32 bits: what each frame moves the froxels' points along.
  const GOLDEN_SHARE: u32 = 2_654_435_769;

  /// Takes this frame's volumetric lighting: the froxels made or kept where the froxel volume draws, which is lit and
  /// solid, dropped where it does not.
  pub(crate) fn prepare(&mut self, device: &wgpu::Device, options: &RenderViewOptions) {
    let settings = options.features.volumetric;

    if !(settings.is_froxels() && options.mode.is_lit && !options.mode.is_wireframe) {
      self.uniform = None;
      self.froxels = None;

      return;
    }

    let volume: &mut FroxelVolume = self.froxels.get_or_insert_with(|| FroxelVolume::new(device));

    // A grid laid along another distance holds what stood elsewhere, which reprojecting it would smear in: its history
    // starts again.
    if self
      .uniform
      .as_ref()
      .is_some_and(|uniform| uniform.size.w != settings.distance)
    {
      volume.histories.invalidate();
    }

    let [width, height, depth] = FroxelVolume::SIZE;
    // Each frame's points a golden share further along their slices, so the history gathers the whole of each: the
    // share's 32 bits times the frame, wrapping, which keeps every frame's step exact however long the view runs.
    let jitter: f32 = volume.histories.get_frame().wrapping_mul(Self::GOLDEN_SHARE) as f32 / 4_294_967_296.0;

    self.uniform = Some(FroxelUniform {
      size: Vec4::new(width as f32, height as f32, depth as f32, settings.distance),
      params: Vec4::new(
        settings.intensity,
        settings.anisotropy.clamp(0.0, 0.95),
        jitter,
        if volume.histories.is_valid() { 1.0 } else { 0.0 },
      ),
    });
  }

  /// Whether the froxels draw this frame, in place of the sun's and the lights' shafts.
  pub(crate) fn is_froxeled(&self) -> bool {
    self.uniform.is_some() && self.froxels.is_some()
  }

  /// Adds the shadowed lights' shafts (`accum_volumetric`), or the froxel volume's froxels in place of both shafts,
  /// for the sun shafts' composite.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    lights: &'a LightsFeature,
    atlas: LightShadowAtlas<'a>,
  ) -> VolumetricShafts {
    let volumetric_lights: Option<GraphTexture> =
      self.add_volumetric_light_passes(GraphDeclaration::new(graph, bindings, runtime), record, lights, atlas);
    let froxels: Option<Froxels> =
      self.add_froxel_passes(GraphDeclaration::new(graph, bindings, runtime), record, lights, atlas);

    VolumetricShafts {
      volumetric_lights,
      is_froxeled: self.is_froxeled(),
      froxels,
    }
  }

  /// Adds the shadowed lights' shafts at half the frame's size, added up over the frame's depth for the sun shafts'
  /// composite; answers them, none where the froxels draw instead or no light draws shafts.
  fn add_volumetric_light_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      view,
      textures,
      handles,
      lit,
      ..
    }: ViewRecord<'a>,
    lights: &'a LightsFeature,
    atlas: LightShadowAtlas<'a>,
  ) -> Option<GraphTexture> {
    let lighting: UniformBinding<LightingUniform> = lit.lighting;
    if self.is_froxeled() || !lights.has_volumes() {
      return None;
    }

    let (width, height) = (handles.size.0.div_ceil(2), handles.size.1.div_ceil(2));
    let target: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "volumetric lights",
      width,
      height,
      VolumetricLightPass::FORMAT,
    ));
    let depth: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "volumetric lights depth",
      width,
      height,
      ViewTargets::DEPTH,
    ));
    let parameters: VolumetricLightParameters<'_> = VolumetricLightParameters {
      volumetric_lights: StorageArray::new(bindings.import_buffer(
        &mut *graph,
        "volumetric lights",
        &lights.volume_buffer,
      )),
      records: StorageArray::new(bindings.import_buffer(&mut *graph, "light records", &lights.record_buffer)),
      shadow_atlas: bindings.import_view(&mut *graph, "light shadow atlas", atlas.view),
      shadow_sampler: atlas.sampler,
      volumes: runtime.push_uniform(lights.get_volumes_uniform()),
      depth_target: handles.depth,
      lighting,
    };
    let slices: &'a [u32] = lights.get_volume_slices();

    graph
      .add_raster_pass("volumetric lights depth")
      .parameters(&parameters)
      .depth(GraphDepthAttachment::new(depth, wgpu::LoadOp::Clear(0.0)))
      .record(move |context| {
        passes
          .weather
          .volumetric_lights
          .record_depth(context, view, &parameters, textures);
      });
    graph
      .add_raster_pass("volumetric lights")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(
        target,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .depth(GraphDepthAttachment::new_read_only(depth))
      .record(move |context| {
        passes
          .weather
          .volumetric_lights
          .record(context, view, &parameters, textures, slices);
      });

    Some(target)
  }

  /// Fills the froxels over their history and integrates them along the view; answers the grid's uniform and what was
  /// integrated, for the sun shafts' composite to read in place of both shafts, none where they do not draw.
  fn add_froxel_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord { passes, view, lit, .. }: ViewRecord<'a>,
    lights: &'a LightsFeature,
    atlas: LightShadowAtlas<'a>,
  ) -> Option<Froxels> {
    let (Some(uniform), Some(volume)) = (&self.uniform, &self.froxels) else {
      return None;
    };
    let froxels: UniformBinding<FroxelUniform> = runtime.push_uniform(uniform);
    let history: GraphTexture = bindings.import_view(graph, "froxel history read", volume.histories.get_read());
    let current: GraphTexture = bindings.import_view(graph, "froxel history write", volume.histories.get_written());
    let integrated: GraphTexture = bindings.import_view(graph, "froxels integrated", &volume.integrated);
    let inject: FroxelInjectParameters<'a> = FroxelInjectParameters {
      lighting: lit.lighting,
      sun_maps: lit.sun_maps,
      shadows: lit.shadows,
      records: StorageArray::new(bindings.import_buffer(graph, "light records", &lights.record_buffer)),
      counts: StorageArray::new(bindings.import_buffer(graph, "light cluster counts", &lights.counts)),
      items: StorageArray::new(bindings.import_buffer(graph, "light cluster items", &lights.items)),
      lights: runtime.push_uniform(&lights.uniform),
      shadow_atlas: bindings.import_view(graph, "light shadow atlas", atlas.view),
      shadow_sampler: atlas.sampler,
      froxels,
      froxel_history: history,
      froxel_sampler: passes.weather.froxels.get_sampler(),
      froxel_current: current,
    };
    let integrate: FroxelIntegrateParameters = FroxelIntegrateParameters {
      froxels,
      froxel_scattered: current,
      froxel_integrated: integrated,
    };

    graph
      .add_compute_pass("froxels")
      .parameters(&inject)
      .record(move |context| passes.weather.froxels.record_inject(context, view, &inject));
    graph
      .add_compute_pass("froxels integrate")
      .parameters(&integrate)
      .record(move |context| passes.weather.froxels.record_integrate(context, view, &integrate));

    Some(Froxels {
      uniform: froxels,
      integrated,
    })
  }
}

impl ViewFeature for VolumetricFeature {
  /// The froxels' grids this frame wrote become the ones the next reads, while they draw.
  fn end_frame(&mut self, _end: &mut ViewFrameEnd<'_>) {
    if let (Some(_), Some(froxels)) = (self.uniform, &mut self.froxels) {
      froxels.histories.swap();
    }
  }

  /// A motion restart starts the froxels' history over as if just made, jitter included; a cut only drops the
  /// history, the jitter stepping on.
  fn restart(&mut self, restart: ViewRestart) {
    if let Some(froxels) = &mut self.froxels {
      match restart {
        ViewRestart::Motion => froxels.histories.restart(),
        ViewRestart::Cut => froxels.histories.invalidate(),
      }
    }
  }

  /// What the froxels' history owes of the frames it weighs (`FroxelVolume::WARM_UP`), while they draw.
  fn count_warm_up_frames(&self) -> u32 {
    match (self.uniform, &self.froxels) {
      (Some(_), Some(froxels)) => froxels.histories.count_warm_up_frames(FroxelVolume::WARM_UP),
      _ => 0,
    }
  }
}
