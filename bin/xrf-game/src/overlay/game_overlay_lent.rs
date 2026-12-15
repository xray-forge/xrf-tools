use xrf_game_overlay::OverlayHost;

use crate::layer::game_layer_context::GameLayerContext;

/// What the game's overlay lends its tools for one hook: the egui host it owns and the layer context it is given.
pub(crate) struct GameOverlayLent<'a, 'c> {
  pub host: &'a mut OverlayHost,
  pub context: &'a mut GameLayerContext<'c>,
}
