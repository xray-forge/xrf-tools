use xrf_renderer_contract::VertexLayout;
use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphDepthAttachment, GraphTexture, RasterPassBuilder,
};

use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::{
  FOLIAGE_PASSES, LevelShadows, STATIC_PASSES, SWEEP_SLICES, WHOLE_PASSES,
};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::targets::texture_layer::TextureLayer;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::view::view_binding::ViewBinding;

/// A cut's draws in a frame's graph: its view, the buffer and offset of its draw arguments, and its draws by layout.
#[derive(Clone, Copy)]
pub(super) struct CutHandles<'a> {
  pub view: &'a ViewBinding,
  pub args: GraphBuffer,
  pub args_offset: u64,
  pub layouts: [StaticDrawParameters; VertexLayout::COUNT],
}

impl<'a> CutHandles<'a> {
  /// Creates the handles of the cut in `slot` of the view's shadow culls, drawn by `view`.
  pub(super) fn of(record: &ViewRecord<'a>, view: &'a ViewBinding, slot: u32) -> Self {
    let culled = &record.shadow_culls;

    Self {
      view,
      args: culled.args,
      args_offset: culled.get_args_offset(slot),
      layouts: culled.get_layout_draws(&record.statics, slot),
    }
  }

  /// Declares the buffers its draws read on `builder`.
  pub(super) fn declare<'g>(&self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    StaticDraws::declare_layouts(builder.buffer(self.args, GraphBufferAccess::Indirect), &self.layouts)
  }
}

/// Textures the cascades draw into: the maps the sun samples, and the static layers when they exist.
#[derive(Clone, Copy)]
pub(super) struct CascadeTextures {
  pub maps: GraphTexture,
  pub statics: Option<GraphTexture>,
}

/// Passes of cascade `index`'s draw this frame, from its `cut` into its `textures`.
pub(super) struct CascadePasses<'a> {
  pub shadows: &'a LevelShadows,
  pub record: ViewRecord<'a>,
  pub textures: CascadeTextures,
  pub index: usize,
  pub cut: CutHandles<'a>,
}

impl<'a> CascadePasses<'a> {
  /// Adds the cascade's passes for `draw`: its still casters where it draws them, and its trees.
  pub(super) fn add(&self, graph: &mut FrameGraph<'a>, draw: CascadeDraw) {
    match draw {
      CascadeDraw::Full => {
        let [whole_pass, _] = WHOLE_PASSES[self.index];
        let map: TextureLayer = TextureLayer {
          texture: self.textures.maps,
          layer: self.index as u32,
        };

        self.add_casters(graph, whole_pass, map, ShadowCasters::Static);
        self.add_foliage(graph);
      }
      CascadeDraw::Static => {
        let [static_pass, ..] = STATIC_PASSES[self.index];

        if let Some(texture) = self.textures.statics {
          let layer: u32 = self.shadows.cascades[self.index].static_layer;

          self.add_casters(
            graph,
            static_pass,
            TextureLayer { texture, layer },
            ShadowCasters::Static,
          );
        }

        self.add_foliage(graph);
      }
      CascadeDraw::Swaying => self.add_foliage(graph),
      CascadeDraw::Banded(first, last) => self.add_foliage_slices(graph, (first, last)),
    }
  }

  /// Adds the pass `name`, which draws the cut's `casters` over the whole of `target`.
  fn add_casters(&self, graph: &mut FrameGraph<'a>, name: &'static str, target: TextureLayer, casters: ShadowCasters) {
    let cut: CutHandles<'a> = self.cut;
    let ViewRecord { passes, textures, .. } = self.record;

    cut
      .declare(
        graph
          .add_raster_pass(name)
          .depth(GraphDepthAttachment::new(target.texture, wgpu::LoadOp::Clear(0.0)).with_array_layer(target.layer)),
      )
      .record(move |context| {
        passes.lighting.shadow.record_casters(
          context,
          StaticLayoutBindings::new(cut.view, &cut.layouts, textures),
          IndirectArgs {
            buffer: context.get_buffer(cut.args),
            offset: cut.args_offset,
          },
          casters,
        );
      });
  }

  /// Returns the cascade's foliage layer in the maps.
  fn get_foliage_layer(&self) -> TextureLayer {
    TextureLayer {
      texture: self.textures.maps,
      layer: SunShadowMaps::FOLIAGE_FROM + self.index as u32,
    }
  }

  /// Adds the pass that draws the cut's swaying trees over the whole of the cascade's foliage layer.
  fn add_foliage(&self, graph: &mut FrameGraph<'a>) {
    let [foliage_pass] = FOLIAGE_PASSES[self.index];

    self.add_casters(graph, foliage_pass, self.get_foliage_layer(), ShadowCasters::Swaying);
  }

  /// Adds the pass that draws the cut's swaying trees over the `slices` of a sweep in the cascade's foliage layer.
  fn add_foliage_slices(&self, graph: &mut FrameGraph<'a>, slices: (u32, u32)) {
    let Some(maps) = &self.shadows.maps else {
      return;
    };
    let [foliage_pass] = FOLIAGE_PASSES[self.index];
    let region: [u32; 4] = LevelShadows::get_slices_region(slices, SWEEP_SLICES, maps.resolution);
    let TextureLayer { texture, layer } = self.get_foliage_layer();
    let cut: CutHandles<'a> = self.cut;
    let ViewRecord { passes, textures, .. } = self.record;

    cut
      .declare(
        graph
          .add_raster_pass(foliage_pass)
          .depth(GraphDepthAttachment::new(texture, wgpu::LoadOp::Load).with_array_layer(layer)),
      )
      .record(move |context| {
        passes.lighting.shadow.record_tile(
          context,
          region,
          None,
          StaticLayoutBindings::new(cut.view, &cut.layouts, textures),
          IndirectArgs {
            buffer: context.get_buffer(cut.args),
            offset: cut.args_offset,
          },
          ShadowCasters::Swaying,
        );
      });
  }
}
