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
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::level_passes::LevelPasses;

impl LevelLightShadows {
  /// Declares the faces this frame's `prepare` readied, each from its slot of the recording view's shadow culls: every
  /// face drawn into its square in one render pass, and what the drawable `kinds` cast into the translucent tiles of
  /// those whose light casts from them in another.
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
    let (Some(maps), false) = (&self.maps, self.due.is_empty()) else {
      return;
    };

    let scene: &StaticSceneHandles = &statics;
    let atlas: GraphTexture = bindings.import_view(&mut *graph, "light shadow atlas", &maps.atlas);
    // todo: cast the movable objects into the faces, which the shadow cull leaves out since a face is kept until what
    // it casts from changes; a lamp's shadow misses them until they are its casters too.
    let args: GraphBuffer = culled.args;
    // Each slot's draws of its range of the lists.
    let slots: Vec<FaceSlot> = self
      .due
      .iter()
      .map(|due| FaceSlot {
        due: *due,
        layouts: culled.get_layout_draws(scene, due.slot),
      })
      .collect();
    // What stands still of the faces whose static tiles are stale, into those tiles, before any tile is restored.
    let restore: Option<ShadowTileRestoreParameters> =
      maps.statics.as_ref().map(|statics| ShadowTileRestoreParameters {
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
        // A swaying light's face over what stands still, as kept; any other drawn whole.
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

    if let Some(translucents) = &maps.translucents {
      let translucents: GraphTexture =
        bindings.import_view(&mut *graph, "light shadow translucent atlas", translucents);

      self.add_translucents(graph, translucents, passes, kinds);
    }
  }

  /// Declares what the drawable `kinds` cast into the translucent tiles of the faces drawn this frame whose light casts
  /// from them, each cleared first.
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
