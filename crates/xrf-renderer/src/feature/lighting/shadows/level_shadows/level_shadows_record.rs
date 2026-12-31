use xrf_renderer_core::{FrameGraph, GraphDeclaration, GraphDepthAttachment, GraphTexture};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::level_shadows::cascade_passes::CascadePasses;
use crate::feature::lighting::shadows::level_shadows::cascade_textures::CascadeTextures;
use crate::feature::lighting::shadows::level_shadows::cut_handles::CutHandles;
use crate::feature::lighting::shadows::level_shadows::{
  BAND_PASSES, BANDS, BandDue, COPY_PASSES, CascadeDue, LevelShadows,
};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::targets::texture_copy::add_layer_copy;
use crate::frame::targets::texture_layer::TextureLayer;
use crate::pass::build::indirect_args::IndirectArgs;

impl LevelShadows {
  /// Adds the passes of the cascades due this frame and of the bands drawn ahead, each from its slot of the shadow
  /// culls, and of the maps composed.
  ///
  /// A map is composed after its static layer is drawn, with the opaque drawable `kinds` that land in it. The translucent
  /// kinds go into the translucent layers.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    kinds: &[DrawableKindRef<'a>],
  ) {
    if self.due.is_empty() && self.composed.is_empty() && self.bands.is_empty() && self.translucents.is_empty() {
      return;
    }

    let textures: CascadeTextures = CascadeTextures {
      maps: record.lit.sun_maps.cascades,
      statics: self
        .statics
        .as_ref()
        .map(|statics| bindings.import_view(&mut *graph, "sun static shadow maps", &statics.view)),
    };

    for &CascadeDue { index, draw, slot } in &self.due {
      let cut: CutHandles<'a> = CutHandles::of(&record, &self.cascades[index].view, slot);

      CascadePasses {
        shadows: self,
        record,
        textures,
        index,
        cut,
      }
      .add(&mut *graph, draw);
    }

    for &index in &self.composed {
      self.add_composition(&mut *graph, textures, kinds, index);
    }

    for &due in &self.bands {
      self.add_band(&mut *graph, record, textures, due);
    }

    for &index in &self.translucents {
      self.add_translucents(&mut *graph, textures.maps, kinds, index);
    }
  }

  /// Copies the static layer a cascade shows into its map and draws the opaque dynamic casters landing in it over that.
  fn add_composition<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    CascadeTextures { maps, statics }: CascadeTextures,
    kinds: &[DrawableKindRef<'a>],
    index: usize,
  ) {
    let cascade: &ShadowCascadeView = &self.cascades[index];
    let (Some(statics), Some(shown)) = (statics, cascade.shown_static) else {
      return;
    };
    let [copy_pass] = COPY_PASSES[index];

    add_layer_copy(
      &mut *graph,
      copy_pass,
      TextureLayer {
        texture: statics,
        layer: shown,
      },
      TextureLayer {
        texture: maps,
        layer: index as u32,
      },
    );

    for landed in self.list_landed(index) {
      for kind in kinds.iter().filter(|kind| kind.get_kind() == landed.kind) {
        kind.add_sun_pass(
          graph,
          CascadeTarget {
            name: landed.passes[index],
            maps,
            layer: index as u32,
            load: wgpu::LoadOp::Load,
            view: &cascade.dynamic_view,
          },
        );
      }
    }
  }

  /// Draws the translucent casters landing in a cascade into its translucent layer of the `maps`; the first kind clears
  /// it.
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

  /// Adds the pass of a band of a far cascade's next static layer, its static casters over its rows alone.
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
    let cut: CutHandles<'a> = CutHandles::of(&record, view, slot);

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
