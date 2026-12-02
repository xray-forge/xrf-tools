use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_movement::MovementCamera;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::layer::game_layer_context::GameLayerContext;
use crate::run::game_running::GameRunning;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;

/// View state as presentation holds it: follow target, render camera, overlays drawn and debug view shown.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusView {
  /// Follow target: the actor, or a free camera with its flight.
  pub followed: GameFollowed,
  /// Camera the view is drawn through at the status instant, actor eyes or free camera, as the view provider reads it;
  /// `None` while no game runs or before the first loop frame.
  pub camera: Option<MovementCamera>,
  /// Overlay kinds drawn into the view.
  pub drawn: BTreeSet<GameDrawKind>,
  /// Debug view shown instead of the normal picture, or the normal picture.
  pub debug_view: GameDebugView,
}

impl GamePresentationStatusView {
  /// Reads the view state of `context` at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, now: Instant) -> Self {
    let viewpoint: &GameViewpoint = context.flow.get_viewpoint();

    Self {
      followed: viewpoint.get_followed(),
      camera: context
        .flow
        .get_running()
        .and_then(|running: &GameRunning| viewpoint.read_camera(running.get_loop().get_snapshots(), now)),
      drawn: context.panels.get_drawn().clone(),
      debug_view: context.panels.get_debug_view(),
    }
  }
}
