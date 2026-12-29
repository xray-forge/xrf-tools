use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphBufferAccess, GraphDeclaration, GraphDepthAttachment, GraphTexture,
};

use crate::feature::lighting::shadows::atlas::level_light_shadows::{
  FACE_PASSES, FaceDraw, FaceDue, FaceSlot, LevelLightShadows,
};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::lighting::shadows::shadow_tile_restore_parameters::ShadowTileRestoreParameters;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::view_record::ViewRecord;
use crate::pass::build::indirect_args::IndirectArgs;

impl LevelLightShadows {
  /// Adds the passes of the faces `prepare` readied, each from its slot of the recording view's shadow culls.
  ///
  /// One render pass draws every face into its square, and another draws the drawable `kinds` into the translucent
  /// tiles.
  pub(crate) fn add_passes<'a>(
    &'a self,
    GraphDeclaration { graph, bindings, .. }: GraphDeclaration<'_, 'a>,
    ViewRecord {
      passes,
      textures,
      statics,
      shadow_culls: culled,
      ..
    }: ViewRecord<'a>,
    kinds: &[DrawableKindRef<'a>],
  ) {
    let (Some(atlas), false) = (self.maps.atlas.get(), self.due.is_empty()) else {
      return;
    };

    let scene: &StaticSceneHandles = &statics;
    let atlas: GraphTexture = bindings.import_view(&mut *graph, "light shadow atlas", atlas);
    // todo: cast the movable objects into the faces. The shadow cull leaves them out, since a face is kept until its
    // casters change, so a lamp's shadow misses them.
    let args: GraphBuffer = culled.args;
    // Each face with the draws of its slot's range of the lists.
    let slots: Vec<FaceSlot> = self
      .due
      .iter()
      .map(|due| FaceSlot {
        due: *due,
        layouts: culled.get_layout_draws(scene, due.slot),
      })
      .collect();
    // Still casters go into the stale static tiles before any tile is restored from them.
    let restore: Option<ShadowTileRestoreParameters> =
      self.maps.statics.get().map(|statics| ShadowTileRestoreParameters {
        static_atlas: bindings.import_view(&mut *graph, "light shadow static atlas", statics),
      });
    let statics: Vec<FaceSlot> = slots
      .iter()
      .filter(|slot| slot.due.draw == FaceDraw::Static)
      .copied()
      .collect();

    if let (Some(restore), false) = (restore, statics.is_empty()) {
      statics
        .iter()
        .fold(
          graph
            .add_raster_pass(FACE_PASSES[1])
            .depth(GraphDepthAttachment::new(restore.static_atlas, wgpu::LoadOp::Load))
            .buffer(args, GraphBufferAccess::Indirect),
          |builder, slot| StaticDraws::declare_layouts(builder, &slot.layouts),
        )
        .record(move |context| {
          let args: &wgpu::Buffer = context.get_buffer(args);

          for FaceSlot { due, layouts, .. } in &statics {
            passes.lighting.shadow.record_tile(
              context,
              due.tile.get_region(),
              None,
              StaticLayoutBindings::new(&self.views[due.view], layouts, textures),
              IndirectArgs {
                buffer: args,
                offset: culled.get_args_offset(due.slot),
              },
              ShadowCasters::Static,
            );
          }
        });
    }

    let is_restored: bool = slots.iter().any(|slot| slot.due.draw != FaceDraw::Whole);
    let builder = slots.iter().fold(
      graph
        .add_raster_pass(FACE_PASSES[0])
        .depth(GraphDepthAttachment::new(atlas, wgpu::LoadOp::Load))
        .buffer(args, GraphBufferAccess::Indirect),
      |builder, slot| StaticDraws::declare_layouts(builder, &slot.layouts),
    );
    let builder = match restore.filter(|_| is_restored) {
      Some(restore) => builder.parameters(&restore),
      None => builder,
    };

    builder.record(move |context| {
      let args: &wgpu::Buffer = context.get_buffer(args);

      for FaceSlot { due, layouts, .. } in &slots {
        // A swaying light's face is drawn over its static tile, and any other is drawn whole.
        let (restored, casters): (Option<&ShadowTileRestoreParameters>, ShadowCasters) = match (due.draw, &restore) {
          (FaceDraw::Static | FaceDraw::Swaying, Some(restore)) => (Some(restore), ShadowCasters::Swaying),
          _ => (None, ShadowCasters::All),
        };

        passes.lighting.shadow.record_tile(
          context,
          due.tile.get_region(),
          restored,
          StaticLayoutBindings::new(&self.views[due.view], layouts, textures),
          IndirectArgs {
            buffer: args,
            offset: culled.get_args_offset(due.slot),
          },
          casters,
        );
      }
    });

    if let Some(translucents) = self.maps.translucents.get() {
      let translucents: GraphTexture =
        bindings.import_view(&mut *graph, "light shadow translucent atlas", translucents);

      self.add_translucents(graph, translucents, passes, kinds);
    }
  }

  /// Adds the pass that clears the translucent tiles of this frame's faces and draws the drawable `kinds` their lights
  /// cast.
  fn add_translucents<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    translucents: GraphTexture,
    passes: LevelPasses<'a>,
    kinds: &[DrawableKindRef<'a>],
  ) {
    let faces: Vec<FaceDue> = self.due.iter().filter(|due| !due.casting.is_empty()).copied().collect();

    if faces.is_empty() {
      return;
    }

    let kinds: Vec<DrawableKindRef<'a>> = kinds
      .iter()
      .filter(|kind| faces.iter().any(|due| due.casting.has(kind.get_kind())))
      .copied()
      .collect();

    kinds
      .iter()
      .fold(
        graph
          .add_raster_pass(FACE_PASSES[2])
          .depth(GraphDepthAttachment::new(translucents, wgpu::LoadOp::Load)),
        |builder, kind| kind.declare(builder),
      )
      .record(move |context| {
        for due in &faces {
          passes.lighting.shadow.record_clear(context, due.tile.get_region());

          for kind in kinds.iter().filter(|kind| due.casting.has(kind.get_kind())) {
            kind.record_shadow(context, &self.views[due.view]);
          }
        }
      });
  }
}
