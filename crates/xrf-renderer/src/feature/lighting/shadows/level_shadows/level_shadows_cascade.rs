use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphBuffer, GraphBufferAccess, GraphDepthAttachment, GraphTexture, RasterPassBuilder,
};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::{
  KEPT_PASSES, LevelShadows, STATIC_PASSES, SWAY_PASSES, SWEEP_SLICES, WHOLE_PASSES,
};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::lighting::shadows::shadow_tile_restore_parameters::ShadowTileRestoreParameters;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::targets::texture_copy::add_layer_copy;
use crate::frame::targets::texture_layer::TextureLayer;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::view::view_binding::ViewBinding;

/// A cut's draws in a frame's graph: its view, the buffer and offset of its draw arguments, and its draws by layout.
#[derive(Clone, Copy)]
pub(super) struct CutHandles<'a> {
  pub view: &'a ViewBinding,
  pub args: GraphBuffer,
  pub args_offset: u64,
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
}

impl<'a> CutHandles<'a> {
  /// Creates the handles of the cut in `slot` of the view's shadow culls, drawn by `view`.
  ///
  /// A kept layer's copy has no slot and draws nothing, so it takes the camera's lists, which are never read.
  pub(super) fn of(record: &ViewRecord<'a>, view: &'a ViewBinding, slot: Option<u32>) -> Self {
    let culled = &record.shadow_culls;

    Self {
      view,
      args: culled.args,
      args_offset: slot.map_or(0, |slot| culled.get_args_offset(slot)),
      layouts: slot.map_or_else(
        || record.statics.get_camera_draws().layouts,
        |slot| culled.get_layout_draws(&record.statics, slot),
      ),
    }
  }

  /// Declares the buffers its draws read on `builder`.
  pub(super) fn declare<'g>(&self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    StaticDraws::declare_layouts(builder.buffer(self.args, GraphBufferAccess::Indirect), &self.layouts)
  }
}

/// Textures the cascades draw into: the maps the sun samples, and the static and kept layers when they exist.
#[derive(Clone, Copy)]
pub(super) struct CascadeTextures {
  pub maps: GraphTexture,
  pub statics: Option<GraphTexture>,
  pub kept: Option<GraphTexture>,
}

/// Passes of cascade `index` this frame: its `cut`, its `textures`, and the drawable `kinds` that land in it.
pub(super) struct CascadePasses<'a, 'k> {
  pub shadows: &'a LevelShadows,
  pub record: ViewRecord<'a>,
  pub kinds: &'k [DrawableKindRef<'a>],
  pub textures: CascadeTextures,
  pub index: usize,
  pub cut: CutHandles<'a>,
}

impl<'a> CascadePasses<'a, '_> {
  /// Adds the cascade's passes for `draw`.
  ///
  /// The trees' leaves go into its foliage layer whenever its trees are drawn. The dynamic casters are then drawn over
  /// a static or kept layer's copy.
  pub(super) fn add(&self, graph: &mut FrameGraph<'a>, bindings: &mut GraphBindings<'a>, draw: CascadeDraw) {
    let CascadeTextures { maps, statics, kept } = self.textures;
    let layer: u32 = self.index as u32;

    match (draw, statics, kept) {
      (CascadeDraw::Cached, _, Some(kept)) => {
        self.copy_kept(graph, kept);
        self.add_moving(graph, self.cut.view);
      }
      (CascadeDraw::Banded(first, last), Some(_), _) => {
        let target: GraphTexture = self.get_target(draw);

        self.add_swept(graph, bindings, target, (first, last));
        self.copy_target(graph, target);
        self.add_moving(graph, &self.shadows.cascades[self.index].dynamic_view);
      }
      (CascadeDraw::Static | CascadeDraw::Swaying, Some(statics), _) => {
        let [static_pass, copy_pass, sway_pass, foliage_pass] = STATIC_PASSES[self.index];
        let target: GraphTexture = self.get_target(draw);
        let shown: TextureLayer = TextureLayer {
          texture: statics,
          layer: self.shadows.cascades[self.index].static_layer,
        };

        if draw == CascadeDraw::Static {
          self.add_casters(
            graph,
            static_pass,
            shown,
            wgpu::LoadOp::Clear(0.0),
            ShadowCasters::Static,
          );
        }

        let drawn: TextureLayer = TextureLayer { texture: target, layer };

        add_layer_copy(&mut *graph, copy_pass, shown, drawn);
        self.add_casters(graph, sway_pass, drawn, wgpu::LoadOp::Load, ShadowCasters::SwayingSolid);
        self.add_foliage(graph, foliage_pass);
        self.copy_target(graph, target);
        self.add_moving(graph, self.cut.view);
      }
      _ => {
        let [whole_pass, foliage_pass] = WHOLE_PASSES[self.index];

        self.add_casters(
          graph,
          whole_pass,
          TextureLayer { texture: maps, layer },
          wgpu::LoadOp::Clear(0.0),
          ShadowCasters::Solid,
        );
        self.add_foliage(graph, foliage_pass);
      }
    }
  }

  /// Returns the target of the trees: the kept layer where dynamic casters land, so later frames can copy it, else the
  /// maps.
  fn get_target(&self, draw: CascadeDraw) -> GraphTexture {
    LevelShadows::get_kept_target(draw, self.textures.kept, self.shadows.has_moving(self.index))
      .unwrap_or(self.textures.maps)
  }

  /// Copies `target` into the maps when it is the kept layer.
  fn copy_target(&self, graph: &mut FrameGraph<'a>, target: GraphTexture) {
    if target != self.textures.maps {
      self.copy_kept(graph, target);
    }
  }

  /// Copies the cascade's `kept` layer into its map.
  fn copy_kept(&self, graph: &mut FrameGraph<'a>, kept: GraphTexture) {
    let layer: u32 = self.index as u32;

    add_layer_copy(
      graph,
      KEPT_PASSES[self.index][0],
      TextureLayer { texture: kept, layer },
      TextureLayer {
        texture: self.textures.maps,
        layer,
      },
    );
  }

  /// Adds the pass `name`, which draws the cut's `casters` over the whole of `target`.
  fn add_casters(
    &self,
    graph: &mut FrameGraph<'a>,
    name: &'static str,
    target: TextureLayer,
    load: wgpu::LoadOp<f32>,
    casters: ShadowCasters,
  ) {
    let cut: CutHandles<'a> = self.cut;
    let ViewRecord { passes, textures, .. } = self.record;

    cut
      .declare(
        graph
          .add_raster_pass(name)
          .depth(GraphDepthAttachment::new(target.texture, load).with_array_layer(target.layer)),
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

  /// Adds the pass `name`, which draws the cut's foliage alone over the cascade's foliage layer.
  fn add_foliage(&self, graph: &mut FrameGraph<'a>, name: &'static str) {
    self.add_casters(
      graph,
      name,
      self.get_foliage_layer(),
      wgpu::LoadOp::Clear(0.0),
      ShadowCasters::Foliage,
    );
  }

  /// Draws the trees over the `slices` of a sweep, their leaves into the foliage layer and the rest into `target`.
  ///
  /// The rows of the static layer are restored first with a draw, since a depth target takes no partial copy.
  fn add_swept(
    &self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    target: GraphTexture,
    slices: (u32, u32),
  ) {
    let Some(statics) = &self.shadows.statics else {
      return;
    };
    let restore: ShadowTileRestoreParameters = ShadowTileRestoreParameters {
      static_atlas: bindings.import_view(
        &mut *graph,
        "sun static shadow layer",
        &statics.layers[self.shadows.cascades[self.index].static_layer as usize],
      ),
    };
    let trunks: TextureLayer = TextureLayer {
      texture: target,
      layer: self.index as u32,
    };
    let [sway_pass, _, foliage_pass] = SWAY_PASSES[self.index];

    self.add_slices(
      graph,
      sway_pass,
      trunks,
      slices,
      Some(restore),
      ShadowCasters::SwayingSolid,
    );
    self.add_slices(
      graph,
      foliage_pass,
      self.get_foliage_layer(),
      slices,
      None,
      ShadowCasters::Foliage,
    );
  }

  /// Adds the pass `name`, which draws the cut's `casters` over the `slices` of a sweep in `target`, on the rows
  /// `restore` puts back, if any.
  fn add_slices(
    &self,
    graph: &mut FrameGraph<'a>,
    name: &'static str,
    target: TextureLayer,
    slices: (u32, u32),
    restore: Option<ShadowTileRestoreParameters>,
    casters: ShadowCasters,
  ) {
    let Some(maps) = &self.shadows.maps else {
      return;
    };
    let region: [u32; 4] = LevelShadows::get_slices_region(slices, SWEEP_SLICES, maps.resolution);
    let cut: CutHandles<'a> = self.cut;
    let ViewRecord { passes, textures, .. } = self.record;
    let pass = graph
      .add_raster_pass(name)
      .depth(GraphDepthAttachment::new(target.texture, wgpu::LoadOp::Load).with_array_layer(target.layer));

    cut
      .declare(match &restore {
        Some(restore) => pass.parameters(restore),
        None => pass,
      })
      .record(move |context| {
        passes.lighting.shadow.record_tile(
          context,
          region,
          restore.as_ref(),
          StaticLayoutBindings::new(cut.view, &cut.layouts, textures),
          IndirectArgs {
            buffer: context.get_buffer(cut.args),
            offset: cut.args_offset,
          },
          casters,
        );
      });
  }

  /// Draws the opaque dynamic casters landing in the cascade over its whole map, seen by `view`.
  fn add_moving(&self, graph: &mut FrameGraph<'a>, view: &'a ViewBinding) {
    for landed in self.shadows.list_landed(self.index) {
      for kind in self.kinds.iter().filter(|kind| kind.get_kind() == landed.kind) {
        kind.add_sun_pass(
          graph,
          CascadeTarget {
            name: landed.passes[self.index],
            maps: self.textures.maps,
            layer: self.index as u32,
            load: wgpu::LoadOp::Load,
            view,
          },
        );
      }
    }
  }
}
