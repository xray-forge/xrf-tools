use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_movement::MovementCamera;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::layer::game_layer_context::GameLayerContext;
use crate::run::game_running::GameRunning;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;

/// What the view shows as presentation holds it: what it follows, the free camera among it while one flies, the camera
/// it is drawn through, what the developer's tools draw into it and which picture it shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusView {
  /// What the view follows: the actor, or a free camera with its flight.
  pub followed: GameFollowed,
  /// The camera the view is drawn through at the presentation status's instant, the actor's eyes or the free camera,
  /// as the render thread's feed reads it; none while no game runs or before the loop's first frame.
  pub camera: Option<MovementCamera>,
  /// The kinds the tools draw into the view.
  pub drawn: BTreeSet<GameDrawKind>,
  /// The picture the view shows in place of the normal one, or the normal one.
  pub debug_view: GameDebugView,
}

impl GamePresentationStatusView {
  /// What `context`'s view shows at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, now: Instant) -> Self {
    let viewpoint: &GameViewpoint = context.flow.get_viewpoint();

    Self {
      followed: viewpoint.get_followed(),
      camera: context
        .flow
        .get_running()
        .and_then(|running: &GameRunning| viewpoint.read_camera(running.get_loop().get_feed(), now)),
      drawn: context.panels.get_drawn().clone(),
      debug_view: context.panels.get_debug_view(),
    }
  }
}
