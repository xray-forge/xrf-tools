use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_movement::MovementCamera;
use xrf_game_presentation::{GameCameraManager, GameHudPart, GameLayerContext, GameViewTarget};
use xrf_game_server::GameSimulation;

use crate::devtools::game_panels::GamePanels;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// View state as presentation holds it: view target, render camera, overlays drawn, HUD parts hidden and debug view.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GamePresentationStatusView {
  /// View target: the actor, or a free camera with its flight.
  pub(crate) view_target: GameViewTarget,
  /// Camera the view is drawn through at the status instant, actor eyes or free camera, as the view provider reads it;
  /// `None` while no game runs or before the first loop frame.
  pub(crate) camera: Option<MovementCamera>,
  /// Overlay kinds drawn into the view.
  pub(crate) drawn: BTreeSet<GameDrawKind>,
  /// HUD parts the player hid.
  pub(crate) hud_hidden: BTreeSet<GameHudPart>,
  /// Debug view shown instead of the normal picture, or the normal picture.
  pub(crate) debug_view: GameDebugView,
}

impl GamePresentationStatusView {
  /// Reads the view state of `context` at `now`, what the tools draw from `panels`.
  pub(crate) fn read(context: &GameLayerContext<'_>, panels: &GamePanels, now: Instant) -> Self {
    let camera_manager: &GameCameraManager = context.flow.get_camera_manager();

    Self {
      view_target: camera_manager.get_view_target(),
      camera: context
        .server
        .get_simulation()
        .and_then(|simulation: &GameSimulation| camera_manager.read_camera(simulation.get_loop().get_snapshots(), now)),
      drawn: panels.get_drawn().clone(),
      hud_hidden: context.flow.get_hud_visibility().get_hidden(),
      debug_view: panels.get_debug_view(),
    }
  }
}
