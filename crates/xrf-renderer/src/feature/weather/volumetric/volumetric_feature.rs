use xrf_math::glam::Vec4;
use xrf_renderer_contract::{RenderLightLevel, RenderViewOptions};
use xrf_renderer_core::{
  FrameGraph, GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, StorageArray, StorageValue,
  UniformBinding,
};

use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::shadows::atlas::light_shadow_atlas::LightShadowAtlas;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::volumetric::composite::volumetric_composite_draw::VolumetricCompositeDraw;
use crate::feature::weather::volumetric::composite::volumetric_composite_parameters::VolumetricCompositeParameters;
use crate::feature::weather::volumetric::froxels::froxel_inject_parameters::FroxelInjectParameters;
use crate::feature::weather::volumetric::froxels::froxel_integrate_parameters::FroxelIntegrateParameters;
use crate::feature::weather::volumetric::froxels::froxel_uniform::FroxelUniform;
use crate::feature::weather::volumetric::froxels::froxel_volume::FroxelVolume;
use crate::feature::weather::volumetric::froxels::froxels::Froxels;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::targets::view_targets::ViewTargets;

/// Volumetric lighting of a view: the froxels that the sun and the shadowed lights scatter in, and the composite that
/// adds them over the scene and its high part.
#[derive(Default)]
pub(crate) struct VolumetricFeature {
  /// Settings of this frame's froxels, while they are drawn.
  uniform: Option<FroxelUniform>,
  froxels: Option<FroxelVolume>,
  /// Whether the composite adds display values, as the engine does, and not light (`VolumetricCompositeDraw::Over`).
  ///
  /// This holds at the authored levels of linear lighting, where the froxels gather display values (`froxel_inject`).
  is_display_added: bool,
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

    self.is_display_added = options.is_light_linear() && options.features.light_level == RenderLightLevel::Authored;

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

  /// Adds the froxels and their composite, and returns the target the frame draws into after them.
  ///
  /// The returned target is the last frame's scene when the view keeps one, so this frame's scene stays unchanged for
  /// the next frame.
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
  ) -> GraphTexture {
    match self.add_froxel_passes(GraphDeclaration::new(graph, bindings, runtime), record, lights, atlas) {
      Some(froxels) => self.add_composite_pass(graph, record, froxels),
      None => Self::add_carry_over(graph, record),
    }
  }

  /// Adds the fill and the integration of the froxels, and returns them for the composite, or none when they are not
  /// drawn.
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

  /// Adds the composite of `froxels` and returns the target it draws into.
  ///
  /// At the authored levels it reads the scene and writes every pixel into the last frame's target, or into a new one.
  /// At other levels it blends into the frame, copied first into the last frame's target when there is one.
  fn add_composite_pass<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    froxels: Froxels,
  ) -> GraphTexture {
    let ViewRecord {
      passes,
      view,
      handles,
      lit,
      ..
    } = record;
    let parameters: VolumetricCompositeParameters<'a> = VolumetricCompositeParameters {
      depth_target: handles.depth,
      lighting: lit.lighting,
      exposure: StorageValue::new(lit.exposure),
      scene_before: if self.is_display_added {
        handles.scene
      } else {
        handles.nothing
      },
      froxels: froxels.uniform,
      froxel_integrated: froxels.integrated,
      froxel_sampler: passes.weather.froxels.get_sampler(),
    };
    let (draw, load): (VolumetricCompositeDraw, wgpu::LoadOp<wgpu::Color>) = if self.is_display_added {
      (
        VolumetricCompositeDraw::Over,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      )
    } else {
      (VolumetricCompositeDraw::Added, wgpu::LoadOp::Load)
    };
    let scene: GraphTexture = if self.is_display_added {
      handles.previous.map_or_else(
        || {
          let (width, height) = handles.size;

          graph.create_texture(GraphTextureDescriptor::new_2d(
            "scene",
            width,
            height,
            ViewTargets::SCENE,
          ))
        },
        |previous| previous.scene,
      )
    } else {
      Self::add_carry_over(graph, record)
    };

    graph
      .add_raster_pass("volumetric composite")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(scene, load))
      .color(GraphColorAttachment::new(handles.high, wgpu::LoadOp::Load))
      .record(move |context| {
        passes
          .weather
          .volumetric_composite
          .record(context, view, &parameters, draw);
      });

    scene
  }

  /// Copies the frame's scene into the last frame's target, when the view keeps one, and returns the target that the
  /// frame draws into next.
  fn add_carry_over(graph: &mut FrameGraph<'_>, record: ViewRecord<'_>) -> GraphTexture {
    let scene: GraphTexture = record.handles.scene;
    let Some(previous) = record.handles.previous else {
      return scene;
    };

    add_texture_copy(graph, "scene carry over", scene, previous.scene);

    previous.scene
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
