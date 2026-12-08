use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphBuffer, GraphBufferAccess, GraphDeclaration, GraphDepthAttachment, GraphTexture,
  StorageArray, StorageArrayMut,
};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::level_shadows::{
  BAND_PASSES, BANDS, KEPT_PASSES, LevelShadows, STATIC_PASSES, SWAY_PASSES, SWEEP_SLICES, WHOLE_PASSES,
};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::lighting::shadows::shadow_tile_restore_parameters::ShadowTileRestoreParameters;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::statics::cull::cascade_cull_parameters::CascadeCullParameters;
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::frame::targets::texture_copy::add_layer_copy;
use crate::frame::targets::texture_layer::TextureLayer;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// A cut's draw as a frame's graph knows it: the view it is drawn by, the buffer its draws' arguments stand in and where
/// they start, and what it draws, layout by layout, from its range of the lists.
#[derive(Clone, Copy)]
struct CutHandles<'a> {
  view: &'a ViewBinding,
  args: GraphBuffer,
  args_offset: u64,
  layouts: [StaticDrawParameters; StaticLayout::COUNT],
}

/// What the cascades draw into as a frame's graph knows it: the maps the sun samples, and the static and kept layers
/// where they are made.
#[derive(Clone, Copy)]
struct CascadeTextures {
  maps: GraphTexture,
  statics: Option<GraphTexture>,
  kept: Option<GraphTexture>,
}

impl LevelShadows {
  /// Declares the cascades due this frame and the bands drawn ahead: every one culled into its range of the shared lists
  /// in one dispatch a phase, then each cascade drawn into its layer of the maps, whole or over its static layer's copy
  /// with what of the drawable `kinds` moves over those it lands in, and each band into its cascade's hidden static
  /// layer.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    kinds: &[DrawableKindRef<'a>],
  ) {
    let ViewRecord {
      passes,
      statics: scene,
      cull: params,
      lit,
      ..
    } = record;

    let Some(culls) = self
      .culls
      .as_ref()
      .filter(|_| !self.due.is_empty() || !self.bands.is_empty())
    else {
      return;
    };

    let textures: CascadeTextures = CascadeTextures {
      maps: lit.sun_maps.cascades,
      statics: self
        .statics
        .as_ref()
        .map(|statics| bindings.import_view(&mut *graph, "sun static shadow maps", &statics.view)),
      kept: self
        .kept
        .as_ref()
        .map(|kept| bindings.import_view(&mut *graph, "sun kept shadow maps", &kept.view)),
    };
    let args: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow draw arguments", culls.get_args());
    let lists: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow lists", culls.get_lists());
    // A kept layer's copy draws nothing, so the first slot's ranges it is given are never read.
    let handles = |view: &'a ViewBinding, slot: Option<u32>| -> CutHandles<'a> {
      let slot: u32 = slot.unwrap_or(0);
      let (offset, size): (u64, u64) = culls.get_list_range(slot);

      CutHandles {
        view,
        args,
        args_offset: culls.get_args_offset(slot),
        layouts: scene.get_layout_draws(StorageArray::new_range(lists, offset, size)),
      }
    };
    let due: Vec<(usize, CascadeDraw, CutHandles<'a>)> = self
      .due
      .iter()
      .map(|&(index, draw, slot)| (index, draw, handles(&self.cascades[index].view, slot)))
      .collect();
    let bands: Vec<(usize, u32, u32, CutHandles<'a>)> = self
      .bands
      .iter()
      .filter_map(|&(index, band, layer, slot)| {
        Some((
          index,
          band,
          layer,
          handles(self.cascades[index].band.as_ref()?, Some(slot)),
        ))
      })
      .collect();

    if culls.get_count() > 0 {
      let cull: StaticCullParameters = scene.get_cull_parameters(
        StorageArrayMut::new_range(lists, 0, culls.get_lists_size()),
        StorageArrayMut::new(args),
      );
      let cascades: CascadeCullParameters = CascadeCullParameters {
        cascades: runtime.push_uniform(culls.get_uniform()),
      };

      graph
        .add_compute_pass("sun shadow cull")
        .parameters(&cull)
        .parameters(&cascades)
        .record(move |context| passes.scene.cull.record_cascades(context, &cull, &cascades, params));
    }

    for (index, draw, handles) in due {
      self.add_cascade(
        (&mut *graph, &mut *bindings),
        record,
        kinds,
        textures,
        (index, draw, handles),
      );
    }

    let (Some(statics), Some(resolution)) = (textures.statics, self.maps.as_ref().map(|maps| maps.resolution)) else {
      return;
    };

    for (
      index,
      band,
      layer,
      CutHandles {
        view,
        args,
        args_offset,
        layouts,
      },
    ) in bands
    {
      StaticDraws::declare_layouts(
        graph
          .add_raster_pass(BAND_PASSES[index][0])
          .depth(GraphDepthAttachment::new(statics, wgpu::LoadOp::Load).with_array_layer(layer))
          .buffer(args, GraphBufferAccess::Indirect),
        &layouts,
      )
      .record(move |context| {
        let args: &wgpu::Buffer = context.get_buffer(args);

        passes.lighting.shadow.record_tile(
          context,
          Self::get_slices_region((band, band + 1), BANDS, resolution),
          None,
          StaticLayoutBindings::new(view, &layouts, record.textures),
          IndirectArgs {
            buffer: args,
            offset: args_offset,
          },
          ShadowCasters::Static,
        );
      });
    }
  }

  /// Declares cascade `index` drawn as `draw` with its cut's `handles`: its layer of the maps copied from its kept
  /// layer, a band of its static layer restored, its static layer copied in under the trees, or drawn whole; then what
  /// of the drawable `kinds` moves and lands in it, over a static or kept layer's copy.
  fn add_cascade<'a>(
    &'a self,
    (graph, bindings): (&mut FrameGraph<'a>, &mut GraphBindings<'a>),
    ViewRecord { passes, textures, .. }: ViewRecord<'a>,
    kinds: &[DrawableKindRef<'a>],
    CascadeTextures { maps, statics, kept }: CascadeTextures,
    (
      index,
      draw,
      CutHandles {
        view,
        args,
        args_offset,
        layouts,
      },
    ): (usize, CascadeDraw, CutHandles<'a>),
  ) {
    let layer: u32 = index as u32;
    let static_layer: u32 = self.cascades[index].static_layer;
    let draw_casters = |graph: &mut FrameGraph<'a>,
                        name: &'static str,
                        (target, layer, load): (GraphTexture, u32, wgpu::LoadOp<f32>),
                        casters: ShadowCasters| {
      StaticDraws::declare_layouts(
        graph
          .add_raster_pass(name)
          .depth(GraphDepthAttachment::new(target, load).with_array_layer(layer))
          .buffer(args, GraphBufferAccess::Indirect),
        &layouts,
      )
      .record(move |context| {
        let args: &wgpu::Buffer = context.get_buffer(args);

        passes.lighting.shadow.record_some(
          context,
          StaticLayoutBindings::new(view, &layouts, textures),
          IndirectArgs {
            buffer: args,
            offset: args_offset,
          },
          casters,
        );
      });
    };
    // The dynamic casters landing in the cascade, drawn over its whole map by each kind as `view` sees it.
    let add_moving = |graph: &mut FrameGraph<'a>, view: &'a ViewBinding| {
      for landed in self.dynamic.iter().filter(|landed| landed.cascades[index]) {
        for kind in kinds.iter().filter(|kind| kind.get_kind() == landed.casters.kind) {
          kind.add_sun_pass(
            graph,
            CascadeTarget {
              name: landed.casters.passes[index],
              maps,
              layer,
              view,
            },
          );
        }
      }
    };

    match (draw, statics, kept) {
      (CascadeDraw::Cached, _, Some(kept)) => {
        add_layer_copy(
          &mut *graph,
          KEPT_PASSES[index][0],
          TextureLayer { texture: kept, layer },
          TextureLayer { texture: maps, layer },
        );
        add_moving(&mut *graph, view);
      }
      (CascadeDraw::Banded(first, last), Some(_), kept) => {
        let Some(static_views) = self.statics.as_ref() else {
          return;
        };
        let region: [u32; 4] = Self::get_slices_region(
          (first, last),
          SWEEP_SLICES,
          self.maps.as_ref().map_or(1, |maps| maps.resolution),
        );
        // Its static layer's rows restored by a draw, a depth target taking no partial copy, the trees over them: into
        // its kept layer where anything moving lands, which is then copied in under what moves.
        let restore: ShadowTileRestoreParameters = ShadowTileRestoreParameters {
          static_atlas: bindings.import_view(
            &mut *graph,
            "sun static shadow layer",
            &static_views.layers[static_layer as usize],
          ),
        };
        let kept: Option<GraphTexture> = Self::get_kept_target(draw, kept, self.has_moving(index));
        let target: GraphTexture = kept.unwrap_or(maps);

        StaticDraws::declare_layouts(
          graph
            .add_raster_pass(SWAY_PASSES[index][0])
            .depth(GraphDepthAttachment::new(target, wgpu::LoadOp::Load).with_array_layer(layer))
            .buffer(args, GraphBufferAccess::Indirect)
            .parameters(&restore),
          &layouts,
        )
        .record(move |context| {
          let args: &wgpu::Buffer = context.get_buffer(args);

          passes.lighting.shadow.record_tile(
            context,
            region,
            Some(&restore),
            StaticLayoutBindings::new(view, &layouts, textures),
            IndirectArgs {
              buffer: args,
              offset: args_offset,
            },
            ShadowCasters::Swaying,
          );
        });

        if let Some(kept) = kept {
          add_layer_copy(
            &mut *graph,
            KEPT_PASSES[index][0],
            TextureLayer { texture: kept, layer },
            TextureLayer { texture: maps, layer },
          );
        }

        add_moving(&mut *graph, &self.cascades[index].dynamic_view);
      }
      (CascadeDraw::Static | CascadeDraw::Swaying, Some(statics), kept) => {
        let [static_pass, copy_pass, sway_pass] = STATIC_PASSES[index];
        // Where anything moving lands, the trees go into the kept layer, which later frames copy in under what moves
        // alone.
        let kept: Option<GraphTexture> = Self::get_kept_target(draw, kept, self.has_moving(index));
        let target: GraphTexture = kept.unwrap_or(maps);

        if draw == CascadeDraw::Static {
          draw_casters(
            &mut *graph,
            static_pass,
            (statics, static_layer, wgpu::LoadOp::Clear(0.0)),
            ShadowCasters::Static,
          );
        }

        add_layer_copy(
          &mut *graph,
          copy_pass,
          TextureLayer {
            texture: statics,
            layer: static_layer,
          },
          TextureLayer { texture: target, layer },
        );
        draw_casters(
          &mut *graph,
          sway_pass,
          (target, layer, wgpu::LoadOp::Load),
          ShadowCasters::Swaying,
        );

        if let Some(kept) = kept {
          add_layer_copy(
            &mut *graph,
            KEPT_PASSES[index][0],
            TextureLayer { texture: kept, layer },
            TextureLayer { texture: maps, layer },
          );
        }

        add_moving(&mut *graph, view);
      }
      _ => draw_casters(
        &mut *graph,
        WHOLE_PASSES[index][0],
        (maps, layer, wgpu::LoadOp::Clear(0.0)),
        ShadowCasters::All,
      ),
    }
  }
}
