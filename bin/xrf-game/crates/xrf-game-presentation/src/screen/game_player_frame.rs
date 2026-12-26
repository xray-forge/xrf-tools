use xrf_game_state::GameHandFrame;

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::hud::game_hud_visibility::GameHudVisibility;

/// Input of the player's screens for one overlay build, beside their subscribed models.
#[derive(Clone, Copy)]
pub(crate) struct GamePlayerFrame<'a> {
  /// Firearm in hand in the loop's latest frame.
  pub(crate) hand: Option<&'a GameHandFrame>,
  /// Whether the main menu is open, which hides the player's screens.
  pub(crate) is_menu: bool,
  /// Whether the view is the actor's, over which alone the HUD is drawn.
  pub(crate) is_actor_view: bool,
  /// Visible parts of the HUD.
  pub(crate) visibility: &'a GameHudVisibility,
  /// Tangent of half the world lens's horizontal field of view, which scales the crosshair's gap.
  pub(crate) half_width_tangent: f32,
  /// Items of the tree; `None` before a tree is read.
  pub(crate) catalog: Option<&'a GameItemCatalog>,
  pub(crate) icons: &'a GameItemIcons,
}
