use xrf_renderer_core::{FrameGraph, RasterContext, RasterPassBuilder};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::scene::grass::cards::grass_shadow_casters::GrassShadowCasters;
use crate::pass::view::view_binding::ViewBinding;

/// A drawable kind beside the static scene as a frame's record reaches it, which the consumers drawing every kind alike
/// dispatch through, a match a kind.
#[derive(Clone, Copy)]
#[expect(
  clippy::large_enum_variant,
  reason = "a handful a frame, held in one short list; each cascade's pass copies it, which a box would not let it"
)]
pub(crate) enum DrawableKindRef<'a> {
  /// The grass's cards, where they cast shadows this frame.
  Grass(GrassShadowCasters<'a>),
  /// The static scene's movable objects, where they cast into the sun's cascades this frame.
  Movable(MovableShadowCasters<'a>),
}

impl<'a> DrawableKindRef<'a> {
  pub(crate) fn get_kind(&self) -> DrawableKind {
    match self {
      Self::Grass(_) => DrawableKind::Grass,
      Self::Movable(_) => DrawableKind::Movable,
    }
  }

  /// Declares its draw of what moves every frame into a cascade of the sun's maps, over what that holds.
  pub(crate) fn add_sun_pass(&self, graph: &mut FrameGraph<'a>, target: CascadeTarget<'a>) {
    match self {
      Self::Grass(casters) => casters.add_pass(graph, target),
      Self::Movable(casters) => casters.add_pass(graph, target),
    }
  }

  /// Declares on `builder` what its shadow casters' draw reads, for a pass drawing them into shadow maps.
  pub(crate) fn declare<'g>(&self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    match self {
      Self::Grass(casters) => casters.declare(builder),
      // The movable objects give the lamps no casters, so no lamp's face draws them.
      Self::Movable(_) => builder,
    }
  }

  /// Draws its shadow casters into the map `context`'s pass draws into, seen by `view`, within the region already set.
  pub(crate) fn record_shadow(&self, context: &mut RasterContext<'_>, view: &ViewBinding) {
    match self {
      Self::Grass(casters) => casters.record(context, view),
      // todo: cast the movable objects into the lamps' shadow faces, as `LightCasters` of their own over a cull of the
      // movable rows within a light's reach; a lamp's faces miss them until then.
      Self::Movable(_) => {}
    }
  }
}
