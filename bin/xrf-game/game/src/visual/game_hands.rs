use std::sync::Arc;

/// The first-person hands a weapon is drawn in, as `player_hud::load` reads their section: their model, and the bones a
/// weapon hangs from by its `attach_place_idx`, in their `ancor_*` keys' order.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameHands {
  pub(crate) visual: Option<Arc<str>>,
  pub(crate) anchors: Vec<Arc<str>>,
}
