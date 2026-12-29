use xrf_renderer_core::{
  FrameGraph, GraphBufferAccess, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, GraphTexture,
  GraphTextureDescriptor,
};

use crate::feature::tracing::reflections::draw::denoiser_tile_mask::DenoiserTileMask;
use crate::feature::tracing::reflections::draw::denoiser_tile_mask_draw::DenoiserTileMaskDraw;
use crate::feature::tracing::reflections::draw::denoiser_tile_parameters::DenoiserTileParameters;
use crate::feature::tracing::reflections::draw::reflection_parameters::ReflectionParameters;
use crate::feature::tracing::reflections::draw::reflection_pass::ReflectionPass;
use crate::feature::tracing::reflections::draw::reflection_stage::ReflectionStage;
use crate::feature::tracing::reflections::history::reflection_frame::ReflectionFrame;
use crate::feature::tracing::reflections::history::reflection_frame_handles::ReflectionFrameHandles;
use crate::feature::tracing::reflections::history::reflection_history::ReflectionHistory;
use crate::feature::tracing::reflections::reflection_feature::ReflectionFeature;
use crate::feature::tracing::reflections::trace::denoiser_tile_list::DenoiserTileList;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::view::level_passes::LevelPasses;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::pass::view::view_binding::ViewBinding;

/// Pass of a denoiser stage: its inputs, and its targets with the clear value the stage would write where nothing is
/// traced.
struct DenoiseStage<'a> {
  name: &'static str,
  stage: ReflectionStage,
  parameters: ReflectionParameters<'a>,
  outputs: Vec<GraphColorAttachment>,
}

impl ReflectionFeature {
  /// Declares the denoiser over the trace in `parameters`, at the sizes of `history`, and returns the history written
  /// at the frame's size.
  ///
  /// 1. The guide computes each traced pixel's surface once.
  /// 2. The last frame's reflection is reprojected, and the trace averaged at an eighth of the size.
  /// 3. The trace is filtered across the surface, and resolved over time into the history's `frames`.
  /// 4. The upscale brings the result to the frame's size.
  ///
  /// Each stage is depth tested against its size's mask of `tiles`, and its targets are cleared to what it writes where
  /// nothing is traced: zero for the guide, the reprojection, its variance and the history's surface and distances;
  /// opaque black for the average; and the untraced texel for the prefiltered, resolved and full-size reflections.
  pub(super) fn add_denoise_passes<'a>(
    graph: &mut FrameGraph<'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    parameters: ReflectionParameters<'a>,
    frames: ReflectionFrameHandles,
    tiles: DenoiserTileList,
    history: &ReflectionHistory,
  ) -> GraphTexture {
    let (traced, frame): ((u32, u32), (u32, u32)) = (history.size, history.frame_size);
    let (width, height): (u32, u32) = traced;
    let clear =
      |target: GraphTexture, color: wgpu::Color| GraphColorAttachment::new(target, wgpu::LoadOp::Clear(color));
    let (none, opaque, untraced): (wgpu::Color, wgpu::Color, wgpu::Color) = (
      wgpu::Color::TRANSPARENT,
      wgpu::Color::BLACK,
      ReflectionPass::UNTRACED_CLEAR,
    );
    let ratio: u32 = ReflectionPass::AVERAGE_RATIO;
    let mut create = |label: &'static str, (width, height): (u32, u32), format: wgpu::TextureFormat| -> GraphTexture {
      graph.create_texture(GraphTextureDescriptor::new_2d(label, width, height, format))
    };
    let reprojected: GraphTexture = create("reflections reprojected", (width, height), ReflectionPass::REPROJECTED);
    let variance: GraphTexture = create("reflections variance", (width, height), ReflectionPass::VARIANCE);
    let average: GraphTexture = create(
      "reflections average",
      (width.div_ceil(ratio), height.div_ceil(ratio)),
      ReflectionPass::AVERAGE,
    );
    let prefiltered: GraphTexture = create("reflections prefiltered", (width, height), ReflectionPass::PREFILTERED);
    let guide: GraphTexture = create("reflections guide", (width, height), ReflectionPass::GUIDED);
    let [_, written] = frames.radiance;
    let [_, written_surface] = frames.surface;
    let [_, written_held] = frames.held;
    let [previous_full, written_full] = frames.full;
    let guided: ReflectionParameters<'a> = ReflectionParameters { guide, ..parameters };
    let stages: [DenoiseStage<'a>; 6] = [
      DenoiseStage {
        name: ReflectionTrace::GUIDE_PASS,
        stage: ReflectionStage::Guide,
        parameters,
        outputs: vec![clear(guide, none)],
      },
      DenoiseStage {
        name: ReflectionTrace::REPROJECT_PASS,
        stage: ReflectionStage::Reproject,
        parameters: guided,
        outputs: vec![clear(reprojected, none), clear(variance, none)],
      },
      DenoiseStage {
        name: ReflectionTrace::AVERAGE_PASS,
        stage: ReflectionStage::Average,
        parameters: ReflectionParameters { reprojected, ..guided },
        outputs: vec![clear(average, opaque)],
      },
      DenoiseStage {
        name: ReflectionTrace::PREFILTER_PASS,
        stage: ReflectionStage::Prefilter,
        parameters: ReflectionParameters {
          variance,
          average,
          ..guided
        },
        outputs: vec![clear(prefiltered, untraced)],
      },
      DenoiseStage {
        name: ReflectionTrace::RESOLVE_PASS,
        stage: ReflectionStage::Resolve,
        parameters: ReflectionParameters {
          reprojected,
          variance,
          average,
          prefiltered,
          ..guided
        },
        outputs: vec![
          clear(written, untraced),
          clear(written_surface, none),
          clear(written_held, none),
        ],
      },
      DenoiseStage {
        name: ReflectionTrace::UPSCALE_PASS,
        stage: ReflectionStage::Upscale,
        parameters: ReflectionParameters {
          resolved: written,
          history_full: previous_full,
          ..guided
        },
        outputs: vec![clear(written_full, untraced)],
      },
    ];
    let mut add_mask = |mask: DenoiserTileMask| {
      Self::add_tile_mask(
        &mut *graph,
        passes,
        view,
        parameters,
        tiles,
        mask,
        mask.get_size(traced, frame),
      )
    };
    let (traced_mask, average_mask): (GraphTexture, GraphTexture) =
      (add_mask(DenoiserTileMask::Traced), add_mask(DenoiserTileMask::Average));
    // A trace at the frame's own size covers the same texels in both masks, so the upscale shares the traced one.
    let frame_mask: GraphTexture = if frame == traced {
      traced_mask
    } else {
      add_mask(DenoiserTileMask::Frame)
    };

    for DenoiseStage {
      name,
      stage,
      parameters,
      outputs,
    } in stages
    {
      let mask: GraphTexture = match stage.get_mask() {
        DenoiserTileMask::Traced => traced_mask,
        DenoiserTileMask::Average => average_mask,
        DenoiserTileMask::Frame => frame_mask,
      };

      outputs
        .into_iter()
        .fold(
          graph
            .add_raster_pass(name)
            .parameters(&parameters)
            .depth(GraphDepthAttachment::new_read_only(mask)),
          |builder, output| builder.color(output),
        )
        .record(move |context| {
          passes
            .tracing
            .reflections
            .record_stage(context, view, &parameters, stage);
        });
    }

    written_full
  }

  /// Declares the pass that marks a `mask` of `width` by `height` texels with a quad for each of the listed `tiles`.
  fn add_tile_mask<'a>(
    graph: &mut FrameGraph<'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    parameters: ReflectionParameters<'a>,
    tiles: DenoiserTileList,
    mask: DenoiserTileMask,
    (width, height): (u32, u32),
  ) -> GraphTexture {
    let listed: DenoiserTileParameters = tiles.to_read();
    let target: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      mask.get_label(),
      width,
      height,
      DenoiserTileMask::FORMAT,
    ));

    graph
      .add_raster_pass(mask.get_pass())
      .parameters(&parameters)
      .parameters(&listed)
      .buffer(tiles.args, GraphBufferAccess::Indirect)
      .depth(GraphDepthAttachment::new(target, wgpu::LoadOp::Clear(0.0)))
      .record(move |context| {
        passes.tracing.reflections.record_tile_mask(
          context,
          view,
          &DenoiserTileMaskDraw {
            mask,
            parameters: &parameters,
            tiles,
          },
        );
      });

    target
  }

  /// Imports the denoiser's history into the frame's graph, the side read and the side written of each texture. `None`
  /// for a raw trace.
  pub(super) fn import_frames<'a>(
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    history: &'a ReflectionHistory,
  ) -> Option<ReflectionFrameHandles> {
    history.frames.as_ref().map(|frames| {
      let [written_frame, read_frame]: [&'a ReflectionFrame; 2] = frames.get_sides();
      let mut import_pair =
        |label: &'static str, texture: fn(&'a ReflectionFrame) -> &'a FrameTexture| -> [GraphTexture; 2] {
          [read_frame, written_frame].map(|frame| bindings.import_view(&mut *graph, label, &texture(frame).view))
        };

      ReflectionFrameHandles {
        radiance: import_pair("reflection history", |frame| &frame.radiance),
        surface: import_pair("reflection history surface", |frame| &frame.surface),
        held: import_pair("reflection history held", |frame| &frame.held),
        full: import_pair("reflection history full", |frame| &frame.full),
      }
    })
  }
}
