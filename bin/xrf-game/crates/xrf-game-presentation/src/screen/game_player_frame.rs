use xrf_game_state::GameHandFrame;

use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::hud::game_hud_visibility::GameHudVisibility;

/// What the player's screens are filled from for one overlay build, beside the models they subscribe to.
#[derive(Clone, Copy)]
pub(crate) struct GamePlayerFrame<'a> {
  /// The firearm in hand in the loop's latest frame.
  pub(crate) hand: Option<&'a GameHandFrame>,
  /// Whether the main menu is open, which covers the player's screens.
  pub(crate) is_menu: bool,
  /// Whether the view is the actor's own, which the HUD is drawn over.
  pub(crate) is_actor_view: bool,
  /// What of the HUD shows.
  pub(crate) visibility: &'a GameHudVisibility,
  /// The tangent of half the horizontal view of the lens the world is drawn with, which the crosshair opens through.
  pub(crate) half_width_tangent: f32,
  /// The tree's items; `None` before a tree is read.
  pub(crate) catalog: Option<&'a GameItemCatalog>,
  pub(crate) icons: &'a GameItemIcons,
}
