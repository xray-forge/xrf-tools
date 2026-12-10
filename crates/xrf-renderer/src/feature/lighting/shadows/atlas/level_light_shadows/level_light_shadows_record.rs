use xrf_renderer_core::{GraphBuffer, GraphBufferAccess, GraphDeclaration, GraphDepthAttachment, GraphTexture};

use crate::feature::lighting::shadows::atlas::level_light_shadows::{
  FACE_PASSES, FaceDraw, FaceDue, FaceSlot, LevelLightShadows,
};
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::lighting::shadows::shadow_tile_restore_parameters::ShadowTileRestoreParameters;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::drawable::drawable_kinds::DrawableKinds;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::pass::build::indirect_args::IndirectArgs;

impl LevelLightShadows {
  /// Declares the faces this frame's `prepare` readied, each from its slot of the recording view's shadow culls: every
  /// face drawn into its square in one render pass, what the drawable `kinds` cast over those whose light casts from
  /// them.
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
    let (Some(atlas), false) = (&self.atlas, self.due.is_empty()) else {
      return;
    };

    let scene: &StaticSceneHandles = &statics;
    let atlas: GraphTexture = bindings.import_view(&mut *graph, "light shadow atlas", atlas);
    // todo: cast the movable objects into the faces, which the shadow cull leaves out since a face is kept until what
    // it casts from changes; a lamp's shadow misses them until they are its casters too.
    let args: GraphBuffer = culled.args;
    // The kinds this frame's record brought, which a face draws only those of.
    let present: DrawableKinds = kinds.iter().map(DrawableKindRef::get_kind).collect();
    // Each slot's draws of its range of the lists.
    let slots: Vec<FaceSlot> = self
      .due
      .iter()
      .map(|due| FaceSlot {
        due: FaceDue {
          casting: due.casting.intersect(present),
          ..*due
        },
        layouts: culled.get_layout_draws(scene, due.slot),
      })
      .collect();
    // What stands still of the faces whose static tiles are stale, into those tiles, before any tile is restored.
    let restore: Option<ShadowTileRestoreParameters> =
      self.statics.as_ref().map(|statics| ShadowTileRestoreParameters {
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
    // The kinds any face this frame draws casters of, which the pass reads.
    let drawn: DrawableKinds = slots
      .iter()
      .fold(DrawableKinds::default(), |drawn, slot| drawn.union(slot.due.casting));
    let drawing: Vec<DrawableKindRef<'a>> = kinds
      .iter()
      .filter(|kind| drawn.has(kind.get_kind()))
      .copied()
      .collect();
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
    let builder = drawing.iter().fold(builder, |builder, kind| kind.declare(builder));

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

        for kind in drawing.iter().filter(|kind| due.casting.has(kind.get_kind())) {
          kind.record_shadow(context, &self.views[due.view]);
        }
      }
    });
  }
}
