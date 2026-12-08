use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphBuffer, GraphBufferAccess, GraphDeclaration, GraphDepthAttachment, GraphTexture,
  StorageArray, StorageArrayMut,
};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::shadow_map_handles::ShadowMapHandles;
use crate::feature::lighting::shadows::level_shadows::{
  BAND_PASSES, FRAME_CLEAR_PASSES, KEPT_PASSES, LevelShadows, STATIC_PASSES, SWAY_PASSES, WHOLE_PASSES,
};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::lighting::shadows::shadow_tile_restore_parameters::ShadowTileRestoreParameters;
use crate::feature::lighting::shadows::shadow_view::ShadowView;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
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

/// A cut's cull and draw as a frame's graph knows them: its draws' arguments, its cull's parameters and what it draws,
/// layout by layout.
#[derive(Clone, Copy)]
struct CutHandles<'a> {
  cut: &'a ShadowView,
  args: GraphBuffer,
  cull: StaticCullParameters,
  layouts: [StaticDrawParameters; StaticLayout::COUNT],
}

/// What the cascades draw into as a frame's graph knows it: the maps the sun samples, and the static and kept layers
/// where they are made.
#[derive(Clone, Copy)]
struct CascadeTextures {
  maps: ShadowMapHandles,
  statics: Option<ShadowMapHandles>,
  kept: Option<ShadowMapHandles>,
}

impl LevelShadows {
  /// Declares the cascades due this frame and the bands drawn ahead: every one culled into its own lists in one compute
  /// pass, then each cascade drawn into its layer of the maps, whole or over its static layer's copy with what of the
  /// drawable `kinds` moves over those it lands in, and each band into its cascade's hidden static layer.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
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

    self.add_frame_layers(&mut *graph, lit.sun_maps.frame, kinds);

    let Some(maps) = lit
      .sun_maps
      .maps
      .filter(|_| !self.due.is_empty() || !self.bands.is_empty())
    else {
      return;
    };
    let textures: CascadeTextures = CascadeTextures {
      maps,
      statics: self
        .statics
        .as_ref()
        .map(|statics| ShadowMapHandles::import(&mut *graph, &mut *bindings, "sun static shadow maps", statics)),
      kept: self
        .kept
        .as_ref()
        .map(|kept| ShadowMapHandles::import(&mut *graph, &mut *bindings, "sun kept shadow maps", kept)),
    };
    let mut import = |cut: &'a ShadowView| -> CutHandles<'a> {
      let args: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow draw arguments", &cut.args);
      let lists: GraphBuffer = bindings.import_buffer(&mut *graph, "sun shadow lists", cut.get_lists());

      CutHandles {
        cut,
        args,
        cull: scene.get_cull_parameters(StorageArrayMut::new(lists), StorageArrayMut::new(args)),
        layouts: scene.get_layout_draws(StorageArray::new(lists)),
      }
    };
    let due: Vec<(usize, CascadeDraw, CutHandles<'a>)> = self
      .due
      .iter()
      .map(|&(index, draw)| (index, draw, import(&self.cascades[index].cut)))
      .collect();
    let bands: Vec<(usize, u32, u32, CutHandles<'a>)> = self
      .bands
      .iter()
      .filter_map(|&(index, band, layer)| Some((index, band, layer, import(self.cascades[index].band.as_ref()?))))
      .collect();
    // A kept layer's copy draws no caster, so its cascade needs no lists; one drawn for the camera (`received_at`)
    // keeps only the trees whose shadows can fall in its view.
    let culls: Vec<(&'a ViewBinding, StaticCullParameters, ShadowCull)> = due
      .iter()
      .filter(|(_, draw, _)| *draw != CascadeDraw::Cached)
      .map(|(index, _, handles)| {
        let kind: ShadowCull = if self.cascades[*index].received_at.is_some() {
          ShadowCull::CascadeReceived
        } else {
          ShadowCull::Cascade
        };

        (&handles.cut.view, handles.cull, kind)
      })
      .chain(
        bands
          .iter()
          .map(|(.., handles)| (&handles.cut.view, handles.cull, ShadowCull::Cascade)),
      )
      .collect();

    culls
      .iter()
      .fold(graph.add_compute_pass("sun shadow cull"), |builder, (_, cull, _)| {
        builder.parameters(cull)
      })
      .record(move |context| {
        for (view, cull, kind) in &culls {
          passes.scene.cull.record_shadow(context, view, cull, params, *kind);
        }
      });

    for (index, draw, handles) in due {
      self.add_cascade(
        (&mut *graph, &mut *bindings),
        record,
        kinds,
        textures,
        (index, draw, handles),
      );
    }

    let Some(statics) = textures.statics else {
      return;
    };

    for (index, band, layer, CutHandles { cut, args, layouts, .. }) in bands {
      let Some(target) = statics.locate(layer) else {
        continue;
      };
      let resolution: u32 = self.get_resolution(index);

      StaticDraws::declare_layouts(
        graph
          .add_raster_pass(BAND_PASSES[index][0])
          .depth(GraphDepthAttachment::new(target.texture, wgpu::LoadOp::Load).with_array_layer(target.layer))
          .buffer(args, GraphBufferAccess::Indirect),
        &layouts,
      )
      .record(move |context| {
        let args: &wgpu::Buffer = context.get_buffer(args);

        passes.lighting.shadow.record_tile(
          context,
          Self::get_band_region(band, resolution),
          None,
          StaticLayoutBindings::new(&cut.view, &layouts, record.textures),
          IndirectArgs::of(args),
          ShadowCasters::Static,
        );
      });
    }
  }

  /// Declares the frame layers due this frame in `maps`, each cleared and drawn with what of the drawable `kinds` moves
  /// every frame and lands in its cascade; cleared alone where none of them draws, so no earlier frame's shows.
  fn add_frame_layers<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    maps: Option<GraphTexture>,
    kinds: &[DrawableKindRef<'a>],
  ) {
    let Some(maps) = maps.filter(|_| !self.frame_due.is_empty()) else {
      return;
    };

    for &index in &self.frame_due {
      let mut load: wgpu::LoadOp<f32> = wgpu::LoadOp::Clear(0.0);

      for landed in self
        .dynamic
        .iter()
        .filter(|landed| landed.is_layered_into(index, self.get_resolution(index)))
      {
        for kind in kinds.iter().filter(|kind| kind.get_kind() == landed.casters.kind) {
          kind.add_sun_pass(
            graph,
            CascadeTarget {
              name: landed.casters.passes[index],
              maps,
              layer: index as u32,
              load,
              view: &self.cascades[index].frame_view,
            },
          );
          load = wgpu::LoadOp::Load;
        }
      }

      if matches!(load, wgpu::LoadOp::Clear(_)) {
        graph
          .add_raster_pass(FRAME_CLEAR_PASSES[index])
          .depth(GraphDepthAttachment::new(maps, load).with_array_layer(index as u32))
          .record(|_| {});
      }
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
    (index, draw, CutHandles { cut, args, layouts, .. }): (usize, CascadeDraw, CutHandles<'a>),
  ) {
    let Some(map) = maps.locate(index as u32) else {
      return;
    };
    let static_layer: u32 = self.cascades[index].static_layer;
    let kept: Option<TextureLayer> = kept.and_then(|kept| kept.locate(index as u32));
    let draw_casters = |graph: &mut FrameGraph<'a>,
                        name: &'static str,
                        (target, load): (TextureLayer, wgpu::LoadOp<f32>),
                        casters: ShadowCasters| {
      StaticDraws::declare_layouts(
        graph
          .add_raster_pass(name)
          .depth(GraphDepthAttachment::new(target.texture, load).with_array_layer(target.layer))
          .buffer(args, GraphBufferAccess::Indirect),
        &layouts,
      )
      .record(move |context| {
        let args: &wgpu::Buffer = context.get_buffer(args);

        passes.lighting.shadow.record_some(
          context,
          StaticLayoutBindings::new(&cut.view, &layouts, textures),
          args,
          casters,
        );
      });
    };
    // The dynamic casters landing in the cascade, drawn over its whole map by each kind as `view` sees it.
    let add_moving = |graph: &mut FrameGraph<'a>, view: &'a ViewBinding| {
      for landed in self
        .dynamic
        .iter()
        .filter(|landed| landed.is_composed_into(index, self.get_resolution(index)))
      {
        for kind in kinds.iter().filter(|kind| kind.get_kind() == landed.casters.kind) {
          kind.add_sun_pass(
            graph,
            CascadeTarget {
              name: landed.casters.passes[index],
              maps: map.texture,
              layer: map.layer,
              load: wgpu::LoadOp::Load,
              view,
            },
          );
        }
      }
    };

    match (draw, statics, kept) {
      (CascadeDraw::Cached, _, Some(kept)) => {
        add_layer_copy(&mut *graph, KEPT_PASSES[index][0], kept, map);
        add_moving(&mut *graph, &cut.view);
      }
      (CascadeDraw::Banded(band), Some(_), kept) => {
        let Some((static_maps, static_local)) = self.statics.as_ref().and_then(|statics| statics.locate(static_layer))
        else {
          return;
        };
        let region: [u32; 4] = Self::get_band_region(band, self.get_resolution(index));
        // Its static layer's rows restored by a draw, a depth target taking no partial copy, the trees over them: into
        // its kept layer where anything moving lands, which is then copied in under what moves.
        let restore: ShadowTileRestoreParameters = ShadowTileRestoreParameters {
          static_atlas: bindings.import_view(
            &mut *graph,
            "sun static shadow layer",
            &static_maps.layers[static_local as usize],
          ),
        };
        let kept: Option<TextureLayer> = Self::get_kept_target(draw, kept, self.has_moving(index));
        let target: TextureLayer = kept.unwrap_or(map);

        StaticDraws::declare_layouts(
          graph
            .add_raster_pass(SWAY_PASSES[index][0])
            .depth(GraphDepthAttachment::new(target.texture, wgpu::LoadOp::Load).with_array_layer(target.layer))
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
            StaticLayoutBindings::new(&cut.view, &layouts, textures),
            IndirectArgs::of(args),
            ShadowCasters::Swaying,
          );
        });

        if let Some(kept) = kept {
          add_layer_copy(&mut *graph, KEPT_PASSES[index][0], kept, map);
        }

        add_moving(&mut *graph, &self.cascades[index].dynamic_view);
      }
      (CascadeDraw::Static | CascadeDraw::Swaying, Some(statics), kept) => {
        let Some(static_target) = statics.locate(static_layer) else {
          return;
        };
        let [static_pass, copy_pass, sway_pass] = STATIC_PASSES[index];
        // Where anything moving lands, the trees go into the kept layer, which later frames copy in under what moves
        // alone.
        let kept: Option<TextureLayer> = Self::get_kept_target(draw, kept, self.has_moving(index));
        let target: TextureLayer = kept.unwrap_or(map);

        if draw == CascadeDraw::Static {
          draw_casters(
            &mut *graph,
            static_pass,
            (static_target, wgpu::LoadOp::Clear(0.0)),
            ShadowCasters::Static,
          );
        }

        add_layer_copy(&mut *graph, copy_pass, static_target, target);
        draw_casters(
          &mut *graph,
          sway_pass,
          (target, wgpu::LoadOp::Load),
          ShadowCasters::Swaying,
        );

        if let Some(kept) = kept {
          add_layer_copy(&mut *graph, KEPT_PASSES[index][0], kept, map);
        }

        add_moving(&mut *graph, &cut.view);
      }
      _ => draw_casters(
        &mut *graph,
        WHOLE_PASSES[index][0],
        (map, wgpu::LoadOp::Clear(0.0)),
        ShadowCasters::All,
      ),
    }
  }
}
