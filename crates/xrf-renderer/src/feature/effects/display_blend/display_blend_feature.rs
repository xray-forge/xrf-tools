use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::{FrameGraph, GraphColorAttachment, GraphTexture, GraphTextureDescriptor, StorageValue};

use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_targets::ViewTargets;

/// Display values of a linear scene, in which the translucent surfaces and the particles blend as the engine blends
/// them. A scene that holds display values already is drawn into directly.
#[derive(Default)]
pub(crate) struct DisplayBlendFeature {
  /// Screen tiles converted this frame, empty where nothing is.
  tiles: ScreenTiles,
}

impl DisplayBlendFeature {
  /// Prepares the conversion of this frame's `tiles`: all that the surfaces and the particles may touch in a linear
  /// scene, or none.
  pub(crate) fn prepare(&mut self, tiles: ScreenTiles) {
    self.tiles = tiles;
  }

  /// Converts the scene of `record` and returns the record with its display values as the scene, or `record` itself
  /// where nothing is converted.
  pub(crate) fn add_shown<'a>(&self, graph: &mut FrameGraph<'a>, record: ViewRecord<'a>) -> ViewRecord<'a> {
    if self.tiles.is_empty() {
      return record;
    }

    let (width, height) = record.handles.size;
    let shown: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "shown scene",
      width,
      height,
      ViewTargets::SCENE,
    ));
    let parameters: DisplayBlendParameters = Self::get_parameters(&record, record.handles.scene);
    let rects: Vec<RenderRect> = self.tiles.get_rects(record.handles.size);

    graph
      .add_raster_pass("scene to shown")
      .color(GraphColorAttachment::new(
        shown,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .parameters(&parameters)
      .record(move |context| {
        record
          .passes
          .effects
          .display_blend
          .record_shown(context, record.view, &parameters, &rects);
      });

    ViewRecord {
      handles: ViewTargetHandles {
        scene: shown,
        ..record.handles
      },
      ..record
    }
  }

  /// Converts the display values that `add_shown` returned as the scene of `shown` back into the scene of `record`.
  /// Adds nothing where nothing was converted.
  pub(crate) fn add_scene<'a>(&self, graph: &mut FrameGraph<'a>, record: ViewRecord<'a>, shown: ViewRecord<'a>) {
    if self.tiles.is_empty() {
      return;
    }

    let parameters: DisplayBlendParameters = Self::get_parameters(&record, shown.handles.scene);
    let rects: Vec<RenderRect> = self.tiles.get_rects(record.handles.size);

    graph
      .add_raster_pass("shown to scene")
      .color(GraphColorAttachment::new(record.handles.scene, wgpu::LoadOp::Load))
      .parameters(&parameters)
      .record(move |context| {
        record
          .passes
          .effects
          .display_blend
          .record_scene(context, record.view, &parameters, &rects);
      });
  }

  fn get_parameters(record: &ViewRecord<'_>, source: GraphTexture) -> DisplayBlendParameters {
    DisplayBlendParameters {
      source,
      lighting: record.lit.lighting,
      exposure: StorageValue::new(record.lit.exposure),
    }
  }
}

impl ViewFeature for DisplayBlendFeature {}
