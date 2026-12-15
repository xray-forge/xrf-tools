use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_movement::MovementCamera;
use xrf_game_presentation::{GameCameraManager, GameLayerContext, GameRunning, GameViewTarget};

use crate::devtools::game_panels::GamePanels;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// View state as presentation holds it: view target, render camera, overlays drawn and debug view shown.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusView {
  /// View target: the actor, or a free camera with its flight.
  pub(crate) view_target: GameViewTarget,
  /// Camera the view is drawn through at the status instant, actor eyes or free camera, as the view provider reads it;
  /// `None` while no game runs or before the first loop frame.
  pub(crate) camera: Option<MovementCamera>,
  /// Overlay kinds drawn into the view.
  pub(crate) drawn: BTreeSet<GameDrawKind>,
  /// Debug view shown instead of the normal picture, or the normal picture.
  pub(crate) debug_view: GameDebugView,
}

impl GamePresentationStatusView {
  /// Reads the view state of `context` at `now`.
  pub(crate) fn read(context: &GameLayerContext<'_>, now: Instant) -> Self {
    let camera_manager: &GameCameraManager = context.flow.get_camera_manager();
    let panels: Option<&GamePanels> = context.extensions.get::<GamePanels>();

    Self {
      view_target: camera_manager.get_view_target(),
      camera: context
        .flow
        .get_running()
        .and_then(|running: &GameRunning| camera_manager.read_camera(running.get_loop().get_snapshots(), now)),
      drawn: panels.map(GamePanels::get_drawn).cloned().unwrap_or_default(),
      debug_view: panels.map(GamePanels::get_debug_view).unwrap_or_default(),
    }
  }
}
