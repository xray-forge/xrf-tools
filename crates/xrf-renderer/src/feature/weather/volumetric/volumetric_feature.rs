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

/// Volumetric lighting of a view: the froxels, which replace the shafts of the sun and the lights, or the shafts of the
/// shadowed lights (`accum_volumetric`). The composite of the sun's shafts adds either.
#[derive(Default)]
pub(crate) struct VolumetricFeature {
  /// Settings of this frame's froxels, while they are drawn.
  uniform: Option<FroxelUniform>,
  froxels: Option<FroxelVolume>,
}

impl VolumetricFeature {
  /// Fractional part of the golden ratio, 0.618..., as a 32-bit fraction: the step of the froxel jitter between frames.
  const GOLDEN_SHARE: u32 = 2_654_435_769;

  /// Takes over the textures of `last`'s froxels, with their history emptied.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.froxels = last.froxels;
    self.restart(ViewRestart::Motion);
  }

  /// Prepares this frame's froxels, or drops them when the view does not draw them or is unlit or wireframe.
  pub(crate) fn prepare(&mut self, device: &wgpu::Device, options: &RenderViewOptions) {
    let settings = options.features.volumetric;

    if !(settings.is_froxels() && options.mode.is_lit && !options.mode.is_wireframe) {
      self.uniform = None;
      self.froxels = None;

      return;
    }

    let volume: &mut FroxelVolume = self.froxels.get_or_insert_with(|| FroxelVolume::new(device));

    // Another reach moves every froxel, so the history no longer matches and starts again.
    if self
      .uniform
      .as_ref()
      .is_some_and(|uniform| uniform.size.w != settings.distance)
    {
      volume.histories.invalidate();
    }

    let [width, height, depth] = FroxelVolume::SIZE;
    // Each frame moves the sample points by a golden share of a slice, so the history covers the whole slice. The
    // integer multiplication wraps, which keeps the step exact for any frame count.
    let jitter: f32 = volume.histories.get_frame().wrapping_mul(Self::GOLDEN_SHARE) as f32 / 4_294_967_296.0;

    self.uniform = Some(FroxelUniform {
      size: Vec4::new(width as f32, height as f32, depth as f32, settings.distance),
      params: Vec4::new(
        settings.intensity,
        settings.anisotropy,
        jitter,
        if volume.histories.is_valid() { 1.0 } else { 0.0 },
      ),
    });
  }

  /// Returns whether the froxels are drawn this frame, in place of the shafts of the sun and the lights.
  pub(crate) fn is_froxeled(&self) -> bool {
    self.uniform.is_some() && self.froxels.is_some()
  }

  /// Adds the shafts of the shadowed lights (`accum_volumetric`) or the froxels, and returns them for the composite of
  /// the sun's shafts.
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

  /// Adds the shafts of the shadowed lights at half the frame's size and returns their target, or none when the froxels
  /// are drawn or no light has shafts.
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

  /// Adds the fill and the integration of the froxels, and returns them for the composite of the sun's shafts, or none
  /// when they are not drawn.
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
  /// Swaps the froxel histories, so the next frame reads what this one wrote.
  fn end_frame(&mut self) {
    if let (Some(_), Some(froxels)) = (self.uniform, &mut self.froxels) {
      froxels.histories.swap();
    }
  }

  /// Restarts the froxel history with its jitter after a motion restart. Other restarts only invalidate the history,
  /// and the jitter continues.
  fn restart(&mut self, restart: ViewRestart) {
    if let Some(froxels) = &mut self.froxels {
      match restart {
        ViewRestart::Motion => froxels.histories.restart(),
        ViewRestart::Cut | ViewRestart::Light => froxels.histories.invalidate(),
      }
    }
  }

  /// Returns the frames that the froxel history still needs (`FroxelVolume::WARM_UP`), while the froxels are drawn.
  fn count_warm_up_frames(&self) -> u32 {
    match (self.uniform, &self.froxels) {
      (Some(_), Some(froxels)) => froxels.histories.count_warm_up_frames(FroxelVolume::WARM_UP),
      _ => 0,
    }
  }
}
