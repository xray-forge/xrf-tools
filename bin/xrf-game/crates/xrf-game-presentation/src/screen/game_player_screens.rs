use std::sync::Arc;

use xrf_game_inventory::HolderSearch;
use xrf_game_loop::{GameLoop, LoopModel};
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameConditionModel, GameEvent, GameInventoryModel, GameState, GameWeaponModel};
use xrf_game_ui::UiHud;

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::hud::game_hud::GameHud;
use crate::hud::game_hud_frame::GameHudFrame;
use crate::hud::game_hud_models::GameHudModels;
use crate::screen::game_player_frame::GamePlayerFrame;
use crate::screen::game_player_overlay::GamePlayerOverlay;
use crate::screen::game_player_window::GamePlayerWindow;
use crate::screen::game_screen::GameScreen;

/// HUD of the running game and the one screen open over it, such as the inventory window.
///
/// The HUD's subscriptions are kept here, since every window also shows the player's inventory.
#[derive(Debug)]
pub(crate) struct GamePlayerScreens {
  crosshair: GameCrosshairConfig,
  models: GameHudModels,
  /// Open screen, or `None`.
  open: Option<GameScreen>,
}

impl GamePlayerScreens {
  /// Creates the screens of `player` with none open, subscribing to the HUD's models in `game_loop`.
  pub(crate) fn new(crosshair: GameCrosshairConfig, game_loop: &GameLoop<GameState>, player: ObjectId) -> Self {
    Self {
      crosshair,
      models: GameHudModels::subscribe(game_loop, player),
      open: None,
    }
  }

  /// Returns whether a screen is open, which holds the input.
  pub(crate) fn is_open(&self) -> bool {
    self.open.is_some()
  }

  /// Opens the player's inventory, replacing any open screen.
  pub(crate) fn open_inventory(&mut self) {
    self.open = Some(GameScreen::Inventory);
  }

  /// Opens the search window when `event` is `player`'s own search of a holder, replacing any open screen.
  pub(crate) fn take_event(&mut self, event: &GameEvent, game_loop: &GameLoop<GameState>, player: ObjectId) {
    if let GameEvent::Search(search) = event
      && search.owner == player
    {
      self.open_search(*search, game_loop);
    }
  }

  /// Opens the window of `search`, replacing any open screen.
  pub(crate) fn open_search(&mut self, search: HolderSearch, game_loop: &GameLoop<GameState>) {
    self.open = Some(GameScreen::search(search, game_loop));
  }

  /// Closes the open screen and drops its subscriptions.
  pub(crate) fn close(&mut self) {
    self.open = None;
  }

  /// Closes the open screen under the main menu (`is_menu`) or by its own rule (`GameScreen::is_gone`).
  pub(crate) fn settle(&mut self, is_menu: bool) {
    if is_menu || self.open.as_ref().is_some_and(GameScreen::is_gone) {
      self.close();
    }
  }

  /// Creates the player's overlay of `frame`, or `None` when it is empty or under the main menu.
  ///
  /// The HUD shows only over the actor's view, and the open window over any view.
  pub(crate) fn create_overlay(&self, frame: GamePlayerFrame<'_>) -> Option<GamePlayerOverlay> {
    if frame.is_menu {
      return None;
    }

    let carried: Option<Arc<LoopModel<GameInventoryModel>>> = self.models.get_inventory();
    let carried: Option<&GameInventoryModel> = carried.as_ref().map(|carried| &carried.model);
    let hud: Option<UiHud> = frame.is_actor_view.then(|| self.create_hud(carried, frame)).flatten();
    let window: Option<GamePlayerWindow> = self
      .open
      .as_ref()
      .zip(carried)
      .and_then(|(screen, carried)| screen.create_window(carried, frame));

    (hud.is_some() || window.is_some()).then(|| GamePlayerOverlay {
      hud,
      window,
      asked: Vec::new(),
    })
  }

  /// Creates the HUD from `frame`, the subscribed models and the quick slots of `carried`, without the hidden parts.
  fn create_hud(&self, carried: Option<&GameInventoryModel>, frame: GamePlayerFrame<'_>) -> Option<UiHud> {
    let weapon: Option<Arc<LoopModel<Option<GameWeaponModel>>>> = self.models.get_weapon();
    let condition: Option<Arc<LoopModel<Option<GameConditionModel>>>> = self.models.get_condition();

    let shown: GameHudFrame<'_> = GameHudFrame {
      hand: frame.hand,
      weapon: weapon.as_ref().and_then(|weapon| weapon.model.as_ref()),
      condition: condition.as_ref().and_then(|condition| condition.model.as_ref()),
      quick: carried.map_or(&[], |carried| &carried.quick),
      is_crosshair_hidden: false,
    };

    GameHud::create(
      shown.leave_hidden(frame.visibility),
      &self.crosshair,
      frame.half_width_tangent,
    )
  }
}
