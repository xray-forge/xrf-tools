use xrf_renderer_core::{FrameGraph, RasterContext, RasterPassBuilder};

use crate::feature::lighting::shadows::cascade_target::CascadeTarget;
use crate::feature::scene::drawable::drawable_kind::DrawableKind;
use crate::feature::scene::drawable::movable::movable_shadow_casters::MovableShadowCasters;
use crate::feature::scene::grass::cards::grass_shadow_casters::GrassShadowCasters;
use crate::pass::view::view_binding::ViewBinding;

/// Shadow casters of a drawable kind beside the static scene, for passes that draw every kind alike.
#[derive(Clone, Copy)]
#[expect(
  clippy::large_enum_variant,
  reason = "a handful a frame, held in one short list; each cascade's pass copies it, which a box would not let it"
)]
pub(crate) enum DrawableKindRef<'a> {
  /// Grass cards, where they cast shadows this frame.
  Grass(GrassShadowCasters<'a>),
  /// Static scene's movable objects, where they cast into the sun cascades this frame.
  Movable(MovableShadowCasters<'a>),
}

impl<'a> DrawableKindRef<'a> {
  pub(crate) fn get_kind(&self) -> DrawableKind {
    match self {
      Self::Grass(_) => DrawableKind::Grass,
      Self::Movable(_) => DrawableKind::Movable,
    }
  }

  /// Declares the draw of the dynamic casters into a sun cascade's map or its translucent layer.
  pub(crate) fn add_sun_pass(&self, graph: &mut FrameGraph<'a>, target: CascadeTarget<'a>) {
    match self {
      Self::Grass(casters) => casters.add_pass(graph, target),
      Self::Movable(casters) => casters.add_pass(graph, target),
    }
  }

  /// Declares on `builder` what drawing the casters into a shadow map reads.
  pub(crate) fn declare<'g>(&self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    match self {
      Self::Grass(casters) => casters.declare(builder),
      // Movable objects cast no lamp shadows, so no lamp's face draws them.
      Self::Movable(_) => builder,
    }
  }

  /// Draws the casters seen by `view` into the map of `context`'s pass, within the region already set.
  pub(crate) fn record_shadow(&self, context: &mut RasterContext<'_>, view: &ViewBinding) {
    match self {
      Self::Grass(casters) => casters.record(context, view),
      // todo: cast the movable objects into the lamps' shadow faces, as `LightCasters` over a cull of the movable rows
      // within a light's reach; lamps miss their shadows until then.
      Self::Movable(_) => {}
    }
  }
}
