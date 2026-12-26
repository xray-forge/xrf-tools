use xrf_game_overlay::OverlayHost;

use crate::layer::game_layer_context::GameLayerContext;

/// Host and layer context the game's overlay lends its tools for one hook.
pub struct GameOverlayLent<'a, 'c> {
  pub host: &'a mut OverlayHost,
  pub context: &'a mut GameLayerContext<'c>,
}
