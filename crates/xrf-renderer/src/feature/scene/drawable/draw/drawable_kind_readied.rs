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

/// A drawable kind as the frame readied it ahead of the static scene's depth, a variant a kind: what the scene group's
/// later phases cull, stand and draw, and the shadows draw its casters from.
#[derive(Clone, Copy)]
#[expect(
  clippy::large_enum_variant,
  reason = "a handful a frame, held in one short list; the kinds' phases copy it, which a box would not let them"
)]
pub(crate) enum DrawableKindReadied<'a> {
  /// The grass planted this frame, and its cards once they stand.
  Grass {
    view: &'a GrassView,
    source: GrassSource<'a>,
    planting: GrassPlanting,
    cards: Option<GrassCardHandles>,
  },
  /// Static scene's movable objects casting into sun cascades this frame. They are culled and drawn into the G-buffer
  /// with the static scene, so only their caster phases live here.
  Movable { view: &'a MovableView },
}

impl<'a> DrawableKindReadied<'a> {
  /// Culls what the kind readied against the static scene's depth this frame: its `pyramid`, reduced through the view
  /// `occlusion` holds.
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

  /// Stands the casters its shadows and its trace draw, where it casts any: the grass's cards.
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

  /// Declares its draw into the G-buffer `targets` hold, seen by `view`.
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

  /// Declares its part of the quad overdraw: its draw replayed over the view's depth into `triangle_ids`, each pixel it
  /// shows the triangle shading it. The movable objects draw with the static scene, which names their triangles.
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

  /// Returns what it casts into the sun cascades and lamp faces this frame, recorded as `record` says.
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
