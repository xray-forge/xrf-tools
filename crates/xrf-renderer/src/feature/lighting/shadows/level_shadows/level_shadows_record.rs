use xrf_renderer_core::{FrameGraph, GraphDeclaration, GraphDepthAttachment, GraphTexture};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::level_shadows_cascade::{
  CascadePasses, CascadeTextures, CutHandles,
};
use crate::feature::lighting::shadows::level_shadows::{BAND_PASSES, BANDS, BandDue, CascadeDue, LevelShadows};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::record::view_record::ViewRecord;
use crate::pass::build::indirect_args::IndirectArgs;

impl LevelShadows {
  /// Declares the cascades due this frame and the bands drawn ahead, each from its slot of the view's shadow culls: each
  /// cascade drawn into its layer of the maps, whole or over its static layer's copy with what of the drawable `kinds`
  /// moves over those it lands in, each band into its cascade's hidden static layer, and the translucent kinds into the
  /// translucent layers of those they land in.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    kinds: &[DrawableKindRef<'a>],
  ) {
    if self.due.is_empty() && self.bands.is_empty() && self.translucents.is_empty() {
      return;
    }

    let textures: CascadeTextures = CascadeTextures {
      maps: record.lit.sun_maps.cascades,
      statics: self
        .statics
        .as_ref()
        .map(|statics| bindings.import_view(&mut *graph, "sun static shadow maps", &statics.view)),
      kept: self
        .kept
        .as_ref()
        .map(|kept| bindings.import_view(&mut *graph, "sun kept shadow maps", &kept.view)),
    };

    for &CascadeDue { index, draw, slot } in &self.due {
      let cut: CutHandles<'a> = CutHandles::of(&record, &self.cascades[index].view, slot);

      CascadePasses {
        shadows: self,
        record,
        kinds,
        textures,
        index,
        cut,
      }
      .add(&mut *graph, &mut *bindings, draw);
    }

    for &due in &self.bands {
      self.add_band(&mut *graph, record, textures, due);
    }

    for &index in &self.translucents {
      self.add_translucents(&mut *graph, textures.maps, kinds, index);
    }
  }

  /// Draws the translucent casters landing in a cascade into its translucent layer of the `maps` alone, the first kind
  /// clearing it.
  fn add_translucents<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    maps: GraphTexture,
    kinds: &[DrawableKindRef<'a>],
    index: usize,
  ) {
    let mut load: wgpu::LoadOp<f32> = wgpu::LoadOp::Clear(0.0);

    for landed in self.dynamic.iter().filter(|landed| landed.is_translucent_in(index)) {
      for kind in kinds.iter().filter(|kind| kind.get_kind() == landed.casters.kind) {
        kind.add_sun_pass(
          graph,
          CascadeTarget {
            name: landed.casters.passes[index],
            maps,
            layer: SunShadowMaps::TRANSLUCENT_FROM + index as u32,
            load,
            view: &self.cascades[index].dynamic_view,
          },
        );
        load = wgpu::LoadOp::Load;
      }
    }
  }

  /// Declares a band of a far cascade's next static layer drawn ahead, its static casters over its rows alone.
  fn add_band<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    textures: CascadeTextures,
    BandDue {
      index,
      band,
      layer,
      slot,
    }: BandDue,
  ) {
    let (Some(statics), Some(maps), Some(view)) = (textures.statics, &self.maps, &self.cascades[index].band) else {
      return;
    };
    let region: [u32; 4] = Self::get_slices_region((band, band + 1), BANDS, maps.resolution);
    let cut: CutHandles<'a> = CutHandles::of(&record, view, Some(slot));

    cut
      .declare(
        graph
          .add_raster_pass(BAND_PASSES[index][0])
          .depth(GraphDepthAttachment::new(statics, wgpu::LoadOp::Load).with_array_layer(layer)),
      )
      .record(move |context| {
        record.passes.lighting.shadow.record_tile(
          context,
          region,
          None,
          StaticLayoutBindings::new(cut.view, &cut.layouts, record.textures),
          IndirectArgs {
            buffer: context.get_buffer(cut.args),
            offset: cut.args_offset,
          },
          ShadowCasters::Static,
        );
      });
  }
}
