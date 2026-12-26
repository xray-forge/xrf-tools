use xrf_renderer_core::{FrameGraph, GraphDeclaration, GraphTexture, UniformBinding};

use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::drawable::movable::movable_view::MovableView;
use crate::feature::scene::grass::build::grass_planting::GrassPlanting;
use crate::feature::scene::grass::cards::grass_card_handles::GrassCardHandles;
use crate::feature::scene::grass::draw::grass_occlusion_parameters::GrassOcclusionParameters;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::grass::level::grass_source::GrassSource;
use crate::feature::scene::statics::cull::static_occlusion_uniform::StaticOcclusionUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::view::view_binding::ViewBinding;

/// Drawable kind readied before the static scene's depth, for the later phases that cull it, draw it and cast its
/// shadows.
#[derive(Clone, Copy)]
#[expect(
  clippy::large_enum_variant,
  reason = "a handful a frame, held in one short list; the kinds' phases copy it, which a box would not let them"
)]
pub(crate) enum DrawableKindReadied<'a> {
  /// Grass planted this frame, and its cards once they are built.
  Grass {
    view: &'a GrassView,
    source: GrassSource<'a>,
    planting: GrassPlanting,
    cards: Option<GrassCardHandles>,
  },
  /// Static scene's movable objects casting into sun cascades this frame. The static scene culls and draws them, so
  /// only their casters are here.
  Movable { view: &'a MovableView },
}

impl<'a> DrawableKindReadied<'a> {
  /// Culls the kind against this frame's static depth: `pyramid`, reduced through the view in `occlusion`.
  pub(crate) fn add_cull(
    &self,
    graph: &mut FrameGraph<'a>,
    pyramid: GraphTexture,
    occlusion: UniformBinding<StaticOcclusionUniform>,
  ) {
    match *self {
      Self::Grass {
        view, source, planting, ..
      } => view.add_cull(graph, source, planting, GrassOcclusionParameters { pyramid, occlusion }),
      Self::Movable { .. } => {}
    }
  }

  /// Builds the casters its shadows and its trace use, which only the grass cards have.
  pub(crate) fn add_casters(&mut self, declaration: GraphDeclaration<'_, 'a>) {
    match self {
      Self::Grass {
        view,
        source,
        planting,
        cards,
      } => *cards = view.add_cards(declaration, *source, *planting),
      Self::Movable { .. } => {}
    }
  }

  /// Declares its draw into the G-buffer `targets`, seen by `view`.
  pub(crate) fn add_draw(
    &self,
    graph: &mut FrameGraph<'a>,
    targets: ViewTargetHandles,
    view: &'a ViewBinding,
    textures: &'a wgpu::BindGroup,
  ) {
    match *self {
      Self::Grass {
        view: grass,
        source,
        planting,
        ..
      } => grass.add_draw(graph, source, targets, planting, view, textures),
      Self::Movable { .. } => {}
    }
  }

  /// Declares its quad overdraw pass, which replays its draw over the view's depth into `triangle_ids`. Movable objects
  /// are covered by the static scene's.
  pub(crate) fn add_triangle_ids(
    &self,
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    triangle_ids: GraphTexture,
  ) {
    match *self {
      Self::Grass {
        view, source, planting, ..
      } => view.add_triangle_ids(graph, source, planting, record, triangle_ids),
      Self::Movable { .. } => {}
    }
  }

  /// Returns its casters for the sun cascades and lamp faces this frame, recorded as `record` says.
  pub(crate) fn get_shadow_casters(
    &self,
    declaration: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) -> Option<DrawableKindRef<'a>> {
    match *self {
      Self::Grass {
        view, source, cards, ..
      } => view
        .get_shadow_casters(declaration, source, record.textures, cards)
        .map(DrawableKindRef::Grass),
      Self::Movable { view } => view.get_shadow_casters(record).map(DrawableKindRef::Movable),
    }
  }
}
