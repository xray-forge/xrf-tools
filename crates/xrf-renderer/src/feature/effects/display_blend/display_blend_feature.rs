use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::{FrameGraph, GraphColorAttachment, GraphTexture, GraphTextureDescriptor, StorageValue};

use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_feature::ViewFeature;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_targets::ViewTargets;

/// Layers of display values over a linear scene, in which the translucent surfaces, the particles and the rain blend as
/// the engine blends them. A scene that holds display values already is drawn into directly.
///
/// A layer starts clear and gathers colour times cover with the cover in alpha, so laying it over the scene once equals
/// blending each surface of it into the scene's display values in turn.
// todo: Drop the layers once the smoke, fire, fences and rain are made for linear light, and blend them straight into
// the scene. The scene is lit in linear light already; only their textures are painted to blend as display colours.
#[derive(Default)]
pub(crate) struct DisplayBlendFeature {
  /// Whether the scene holds linear light this frame, so what blends in it needs a layer.
  is_scene_linear: bool,
  /// Screen tiles the surfaces and the particles may touch this frame, empty where none draws in a layer.
  tiles: ScreenTiles,
}

impl DisplayBlendFeature {
  /// Prepares this frame's layers: `tiles` holds all that the surfaces and the particles may touch in a linear scene
  /// (`is_scene_linear`), or none.
  pub(crate) fn prepare(&mut self, is_scene_linear: bool, tiles: ScreenTiles) {
    self.is_scene_linear = is_scene_linear;
    self.tiles = tiles;
  }

  /// Draws the surfaces and the particles with `draw`, given the record whose scene they draw in: a layer, then laid
  /// over the scene of `record`, or that scene itself where nothing draws in a layer.
  pub(crate) fn add_surfaces<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    draw: impl FnOnce(&mut FrameGraph<'a>, ViewRecord<'a>),
  ) {
    Self::add_layered(graph, record, &self.tiles, draw);
  }

  /// Draws the rain with `draw` as `add_surfaces` does, over the whole screen.
  pub(crate) fn add_rain<'a>(
    &self,
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    draw: impl FnOnce(&mut FrameGraph<'a>, ViewRecord<'a>),
  ) {
    let tiles: ScreenTiles = if self.is_scene_linear {
      ScreenTiles::new_whole()
    } else {
      ScreenTiles::default()
    };

    Self::add_layered(graph, record, &tiles, draw);
  }

  /// Adds a clear layer, what `draw` draws in it, and the pass that lays it over the scene of `record` within `tiles`.
  /// Draws into the scene itself where there are none.
  fn add_layered<'a>(
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    tiles: &ScreenTiles,
    draw: impl FnOnce(&mut FrameGraph<'a>, ViewRecord<'a>),
  ) {
    if tiles.is_empty() {
      return draw(graph, record);
    }

    let (width, height) = record.handles.size;
    let layer: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "display layer",
      width,
      height,
      ViewTargets::SCENE,
    ));
    let rects: Vec<RenderRect> = tiles.get_rects(record.handles.size);
    let parameters: DisplayBlendParameters = DisplayBlendParameters {
      scene: record.handles.scene,
      layer,
      lighting: record.lit.lighting,
      exposure: StorageValue::new(record.lit.exposure),
    };

    graph
      .add_raster_pass("display layer")
      .color(GraphColorAttachment::new(
        layer,
        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
      ))
      .record(|_| {});

    draw(graph, record.with_scene(layer));

    graph
      .add_compute_pass("layer over scene")
      .parameters(&parameters)
      .record(move |context| {
        record
          .passes
          .effects
          .display_blend
          .record(context, record.view, &parameters, &rects);
      });
  }
}

impl ViewFeature for DisplayBlendFeature {}
