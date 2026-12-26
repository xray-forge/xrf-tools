use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::{FrameGraph, GraphColorAttachment, GraphTexture, GraphTextureDescriptor, StorageValue};

use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_targets::ViewTargets;

/// Display values of a linear scene, in which the translucent surfaces and the particles blend as the engine blends
/// them, and a layer of them for the rain. A scene that holds display values already is drawn into directly.
#[derive(Default)]
pub(crate) struct DisplayBlendFeature {
  /// Whether the scene holds linear light this frame, so what blends in it needs converting.
  is_scene_linear: bool,
  /// Screen tiles converted this frame, empty where nothing is.
  tiles: ScreenTiles,
}

impl DisplayBlendFeature {
  /// Prepares the conversion of this frame's `tiles`: all that the surfaces and the particles may touch in a linear
  /// scene (`is_scene_linear`), or none.
  pub(crate) fn prepare(&mut self, is_scene_linear: bool, tiles: ScreenTiles) {
    self.is_scene_linear = is_scene_linear;
    self.tiles = tiles;
  }

  /// Converts the scene of `record` and returns the record with its display values as the scene, or `record` itself
  /// where nothing is converted.
  pub(crate) fn add_shown<'a>(&self, graph: &mut FrameGraph<'a>, record: ViewRecord<'a>) -> ViewRecord<'a> {
    if self.tiles.is_empty() {
      return record;
    }

    let shown: GraphTexture = Self::add_target(&mut *graph, &record, "shown scene");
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

    record.with_scene(shown)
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

  /// Adds a clear layer of display values and returns `record` with it as the scene, or `record` itself where the scene
  /// holds display values. Only what blends by alpha draws in it, since `add_laid` lays its colour over by its cover.
  ///
  /// It costs one pass where converting the scene and back costs two, and keeps what it holds out of the kept frame.
  pub(crate) fn add_layer<'a>(&self, graph: &mut FrameGraph<'a>, record: ViewRecord<'a>) -> ViewRecord<'a> {
    if !self.is_scene_linear {
      return record;
    }

    let layer: GraphTexture = Self::add_target(&mut *graph, &record, "shown layer");

    graph
      .add_raster_pass("shown layer")
      .color(GraphColorAttachment::new(
        layer,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .record(|_| {});

    record.with_scene(layer)
  }

  /// Lays the layer that `add_layer` returned as the scene of `layer` over the scene of `record`. Returns the record
  /// for every later pass, whose scene is the target written, or `record` itself where nothing was layered.
  pub(crate) fn add_laid<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    layer: ViewRecord<'a>,
  ) -> ViewRecord<'a> {
    if !self.is_scene_linear {
      return record;
    }

    let laid: GraphTexture = Self::add_target(&mut *graph, &record, "layered scene");
    let parameters: DisplayBlendParameters = DisplayBlendParameters {
      layer: layer.handles.scene,
      ..Self::get_parameters(&record, record.handles.scene)
    };

    graph
      .add_raster_pass("layer over scene")
      .color(GraphColorAttachment::new(
        laid,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .parameters(&parameters)
      .record(move |context| {
        record
          .passes
          .effects
          .display_blend
          .record_laid(context, record.view, &parameters);
      });

    record.with_scene(laid)
  }

  /// Creates a transient of the scene's size and format.
  fn add_target(graph: &mut FrameGraph<'_>, record: &ViewRecord<'_>, name: &'static str) -> GraphTexture {
    let (width, height) = record.handles.size;

    graph.create_texture(GraphTextureDescriptor::new_2d(name, width, height, ViewTargets::SCENE))
  }

  fn get_parameters(record: &ViewRecord<'_>, source: GraphTexture) -> DisplayBlendParameters {
    DisplayBlendParameters {
      source,
      layer: record.handles.nothing,
      lighting: record.lit.lighting,
      exposure: StorageValue::new(record.lit.exposure),
    }
  }
}

impl ViewFeature for DisplayBlendFeature {}
