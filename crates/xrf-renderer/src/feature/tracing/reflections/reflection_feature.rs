use xrf_renderer_contract::{RenderAppliedReflections, RenderAppliedReport, RenderReflectionSettings, RenderTraceSize};
use xrf_renderer_core::{
  GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, StorageArrayMut,
  StorageValue, UniformBinding,
};

use crate::context::gpu_requirements::can_trace;
use crate::feature::image::resolve::resolve_decisions::ResolveDecisions;
use crate::feature::tracing::reflections::draw::reflection_parameters::ReflectionParameters;
use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;
use crate::feature::tracing::reflections::history::reflection_frame_handles::ReflectionFrameHandles;
use crate::feature::tracing::reflections::history::reflection_history::ReflectionHistory;
use crate::feature::tracing::reflections::reflection_inputs::ReflectionInputs;
use crate::feature::tracing::reflections::reflection_uniform::ReflectionUniform;
use crate::feature::tracing::reflections::reflections_recorded::ReflectionsRecorded;
use crate::feature::tracing::reflections::trace::budgeted_trace_outputs::BudgetedTraceOutputs;
use crate::feature::tracing::reflections::trace::denoiser_tile_list::DenoiserTileList;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::tracing::reflections::trace::reflection_trace_frame::ReflectionTraceFrame;
use crate::feature::tracing::reflections::trace::reflection_trace_out_parameters::ReflectionTraceOutParameters;
use crate::feature::tracing::scene_trace::reflection_scene_parameters::ReflectionSceneParameters;
use crate::feature::tracing::scene_trace::requests::trace_request_handles::TraceRequestHandles;
use crate::feature::tracing::scene_trace::requests::trace_request_parameters::TraceRequestParameters;
use crate::feature::tracing::scene_trace::scene_trace_bindings::SceneTraceBindings;
use crate::feature::tracing::scene_trace::scene_trace_request::SceneTraceRequest;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::wet::wet_feature::WetFeature;
use crate::frame::readback::stats_readback::StatsReadback;
use crate::frame::targets::previous_frame_handles::PreviousFrameHandles;

mod reflection_feature_denoise;

/// Screen-space reflections of a view: this frame's settings and trace, the inputs of their passes, and the state kept
/// between frames.
#[derive(Default)]
pub(crate) struct ReflectionFeature {
  settings: RenderReflectionSettings,
  trace: Option<ReflectionTrace>,
  uniform: ReflectionUniform,
  history: Option<ReflectionHistory>,
  /// Number of rays a raw trace asked for, read back a frame or more late, which sizes its request list.
  demand: Option<StatsReadback>,
}

impl ReflectionFeature {
  /// Takes over the textures of `last`'s history, emptied, and the ray count its request list was sized by.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    self.history = last.history;
    self.demand = last.demand;
    self.restart(ViewRestart::Motion);
  }

  /// Prepares this frame's reflections for the frame as drawn, raw when the view's `resolve` chose DLSS ray
  /// reconstruction.
  ///
  /// While they are traced, it keeps or creates the history and the depth pyramid at the right size and fits the
  /// request list; otherwise it drops them. On a level that is not `wet`, dry surfaces are traced only when the
  /// settings ask for it. The last frame's scene is read when the view holds it (`has_previous`).
  pub(crate) fn prepare(
    &mut self,
    &ViewPrepare {
      device,
      drawn: (width, height),
      options,
      ..
    }: &ViewPrepare<'_>,
    resolve: ResolveDecisions,
    wet: &WetFeature,
    has_previous: bool,
  ) {
    let (is_reconstructed, is_wet): (bool, bool) = (resolve.is_ray_reconstructed, wet.is_wet());
    self.settings = options.features.reflections;
    self.trace = ReflectionTrace::new(options).map(|trace| trace.with_raw(is_reconstructed));

    let Some(trace) = self.trace else {
      self.history = None;

      return;
    };
    let traced: (u32, u32) = ReflectionHistory::get_traced_size(trace, (width, height));

    if !self
      .history
      .as_ref()
      .is_some_and(|it| it.is_sized(trace, (width, height)))
    {
      self.history = Some(ReflectionHistory::new(device, trace, (width, height)));
    }

    let can_trace: bool = can_trace(device);

    let asked: u32 = self.demand.get_or_insert_with(|| StatsReadback::new(device)).take()[0];

    if let Some(history) = &mut self.history {
      let is_traced: bool = self.settings.is_traced && can_trace;
      let pixels: u32 = traced.0 * traced.1;
      let capacity: u32 = if !is_traced {
        0
      } else if trace.is_raw {
        ReflectionHistory::get_raw_capacity(pixels, history.requests.get_capacity(), asked)
      } else {
        pixels.div_ceil(ReflectionHistory::REQUEST_SHARE)
      };

      history.requests.fit(device, capacity);
    }

    let (frame, has_history): (u32, bool) = self
      .history
      .as_ref()
      .map_or((0, false), |it| (it.frame, it.has_history()));

    self.uniform = ReflectionUniform::new(
      &self.settings,
      trace,
      ReflectionTraceFrame {
        frame,
        has_history,
        has_source: has_previous,
        can_trace,
        is_wet,
      },
    );
  }

  pub(crate) fn get_settings(&self) -> RenderReflectionSettings {
    self.settings
  }

  /// Returns this frame's trace, `None` when nothing is traced.
  pub(crate) fn get_trace(&self) -> Option<ReflectionTrace> {
    self.trace
  }

  /// Returns whether the trace runs under ray budgets, as the compute pass that also lists the denoiser's tiles. The
  /// fragment trace lists none, so the denoiser then draws over the whole frame.
  fn is_trace_budgeted(&self) -> bool {
    self.settings.is_ray_budgeted
  }

  /// Writes this frame's trace into `applied`: the strength, the traced share of the frame (full for a raw trace) and
  /// the steps a ray walks; nothing when it is not traced.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport) {
    applied.reflections = self.trace.map(|trace| RenderAppliedReflections {
      intensity: trace.intensity,
      trace_size: if trace.is_raw {
        RenderTraceSize::Full
      } else {
        trace.trace_size
      },
      steps: self.settings.steps,
    });
  }

  /// Declares the passes of the screen-space reflections: the trace over the nearest depth pyramid and, unless it is
  /// raw, the denoiser's. Returns their outputs, `None` when nothing is traced or there is no pyramid.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    ReflectionInputs {
      wet,
      sky,
      scene_trace,
      nearest_depth,
    }: ReflectionInputs<'a>,
  ) -> Option<ReflectionsRecorded> {
    self.trace?;

    let ViewRecord {
      passes,
      view,
      handles: targets,
      lit,
      ..
    } = record;
    let history: &'a ReflectionHistory = self.history.as_ref()?;
    let PreviousFrameHandles {
      scene: source_scene,
      depth: source_depth,
    } = targets.previous?;
    let nearest_depth: GraphTexture = nearest_depth?;
    let reflection: UniformBinding<ReflectionUniform> = runtime.push_uniform(&self.uniform);
    let blue_noise: GraphTexture = bindings.import_view(
      graph,
      "reflection blue noise",
      &passes.weather.water.get_maps().blue_noise,
    );
    let (width, height) = history.size;
    let mut create = |label: &'static str, (width, height): (u32, u32), format: wgpu::TextureFormat| -> GraphTexture {
      graph.create_texture(GraphTextureDescriptor::new_2d(label, width, height, format))
    };
    let traced: GraphTexture = create("reflections traced", (width, height), ReflectionPass::TRACED);
    let ends: GraphTexture = create("reflections ends", (width, height), ReflectionPass::ENDS);
    let tiles: DenoiserTileList = DenoiserTileList::new(graph, history.size);
    let reset: &'a wgpu::Buffer = passes.tracing.reflections.get_tile_reset();

    // Only the budgeted trace lists the tiles with a traced pixel. After the fragment trace the denoiser draws over the
    // whole frame.
    if self.is_trace_budgeted() {
      tiles.add_clear(GraphDeclaration::new(graph, bindings, runtime), reset);
    } else {
      tiles.add_whole(GraphDeclaration::new(graph, bindings, runtime), reset);
    }

    let frames: Option<ReflectionFrameHandles> =
      Self::import_frames(GraphDeclaration::new(graph, bindings, runtime), history);
    let read: [GraphTexture; 3] = frames.as_ref().map_or([targets.nothing; 3], |frames| {
      [frames.radiance[0], frames.surface[0], frames.held[0]]
    });
    let parameters: ReflectionParameters<'_> = ReflectionParameters {
      albedo_target: targets.albedo,
      normal_target: targets.normal,
      material_target: targets.material,
      depth_target: targets.depth,
      light_target: targets.light,
      specular_target: targets.specular.unwrap_or(targets.nothing),
      occlusion_target: targets.occlusion[0],
      wet_surface: wet.surface,
      wet_reach: wet.reach,
      material_lut: lit.material_lut,
      lut_sampler: lit.lut_sampler,
      lighting: lit.lighting,
      reflection,
      exposure: StorageValue::new(lit.exposure),
      motion_target: targets.motion,
      source_scene,
      source_depth,
      nearest_depth,
      blue_noise,
      traced: targets.nothing,
      reprojected: targets.nothing,
      variance: targets.nothing,
      average: targets.nothing,
      prefiltered: targets.nothing,
      history_radiance: read[0],
      history_surface: read[1],
      history_held: read[2],
      resolved: targets.nothing,
      history_full: targets.nothing,
      guide: targets.nothing,
      history_sampler: passes.tracing.reflections.get_sampler(),
    };
    self.add_trace_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      &parameters,
      sky,
      ReflectionTraceOutParameters {
        traced_out: traced,
        ends_out: ends,
        denoiser_tiles_out: StorageArrayMut::new(tiles.tiles),
        denoiser_tile_args: StorageArrayMut::new(tiles.args),
      },
      scene_trace,
    );

    // DLSS ray reconstruction denoises a raw trace in the frame, so combine reads it as traced.
    let Some(frames) = frames else {
      return Some(ReflectionsRecorded {
        radiance: traced,
        ends,
        trace: traced,
      });
    };

    let written_full: GraphTexture = Self::add_denoise_passes(
      graph,
      passes,
      view,
      ReflectionParameters { traced, ..parameters },
      frames,
      tiles,
      history,
    );

    Some(ReflectionsRecorded {
      radiance: written_full,
      ends,
      trace: traced,
    })
  }

  /// Declares the trace of every glossy pixel's ray into the targets of `out`, then of the rays the screen left over
  /// against the level's geometry when `scene_trace` is present. A raw trace also reads back how many rays it asked
  /// for.
  fn add_trace_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord { passes, view, lit, .. }: ViewRecord<'a>,
    parameters: &ReflectionParameters<'a>,
    sky: SkyParameters<'a>,
    out: ReflectionTraceOutParameters,
    scene_trace: Option<TracedScene<'a>>,
  ) {
    let Some(history) = self.history.as_ref() else {
      return;
    };
    let ReflectionTraceOutParameters {
      traced_out: traced,
      ends_out: ends,
      ..
    } = out;
    let parameters: ReflectionParameters<'a> = *parameters;
    let clear = |target: GraphTexture| GraphColorAttachment::new(target, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT));

    let listed: TraceRequestHandles =
      passes
        .tracing
        .scene_trace
        .add_reset(graph, bindings, "reflection trace requests clear", &history.requests);
    let requests: TraceRequestParameters = listed.to_listed();

    if self.is_trace_budgeted() {
      let size: (u32, u32) = history.size;

      graph
        .add_compute_pass(ReflectionTrace::TRACE_PASS)
        .parameters(&parameters)
        .parameters(&sky)
        .parameters(&requests)
        .parameters(&out)
        .record(move |context| {
          passes.tracing.reflections.record_trace_budgeted(
            context,
            view,
            &parameters,
            &sky,
            BudgetedTraceOutputs {
              requests: &requests,
              out: &out,
            },
            size,
          );
        });
    } else {
      graph
        .add_raster_pass(ReflectionTrace::TRACE_PASS)
        .parameters(&parameters)
        .parameters(&sky)
        .parameters(&requests)
        .color(clear(traced))
        .color(clear(ends))
        .record(move |context| {
          passes
            .tracing
            .reflections
            .record_trace(context, view, &parameters, &sky, &requests);
        });
    }

    // Traces the remaining rays against the level's geometry.
    if let Some(TracedScene { trace, textures }) = scene_trace {
      let head = listed.head;

      passes.tracing.scene_trace.add_trace(
        graph,
        SceneTraceRequest {
          dispatch_label: "reflection scene dispatch",
          trace_label: ReflectionTrace::SCENE_PASS,
          handles: listed,
        },
        SceneTraceBindings {
          view,
          parameters: ReflectionSceneParameters {
            lighting: lit.lighting,
            material_lut: lit.material_lut,
            lut_sampler: lit.lut_sampler,
            exposure: StorageValue::new(lit.exposure),
            traced_out: traced,
            ends_out: ends,
            screen_scene: parameters.source_scene,
            screen_depth: parameters.source_depth,
          },
          sky,
          trace,
          textures,
        },
      );

      // Reads back the rays a raw trace asked for, to size its list. The graph cannot see this effect.
      if let (Some(demand), true) = (&self.demand, self.trace.is_some_and(|it| it.is_raw)) {
        graph
          .add_encoder_pass("reflection request demand")
          .buffer(head, GraphBufferAccess::CopySource)
          .keep()
          .record(move |context| {
            let head: &wgpu::Buffer = context.get_buffer(head);

            demand.record(context.get_encoder(), head, 0);
          });
      }
    }
  }
}

impl ViewFeature for ReflectionFeature {
  /// Requests the readback of this frame's ray count, and makes the written history the one the next frame reads.
  fn end_frame(&mut self) {
    if let Some(demand) = &self.demand {
      demand.request();
    }

    if let (Some(_), Some(history)) = (self.trace, &mut self.history) {
      history.swap();
    }
  }

  /// Drops this frame's ray count.
  fn abandon_frame(&mut self) {
    if let Some(demand) = &self.demand {
      demand.abandon();
    }
  }

  /// Restarts the history (`ReflectionHistory::restart`).
  fn restart(&mut self, restart: ViewRestart) {
    if let Some(history) = &mut self.history {
      history.restart(restart);
    }
  }
}
