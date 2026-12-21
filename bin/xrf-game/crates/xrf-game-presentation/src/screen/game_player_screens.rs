use std::sync::Arc;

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

/// What the player sees over the running game: the HUD and the one screen open, such as the inventory window.
/// Presentation's, never the loop's, and gone with the running game. The HUD's models are kept here as its inventory is
/// what every window shows the player carrying.
#[derive(Debug)]
pub(crate) struct GamePlayerScreens {
  crosshair: GameCrosshairConfig,
  models: GameHudModels,
  /// The screen open; `None` with none.
  open: Option<GameScreen>,
}

impl GamePlayerScreens {
  /// Creates the screens of `player` with none open, subscribing to what the HUD shows in `game_loop`.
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

  /// Opens the player's inventory in place of any screen open.
  pub(crate) fn open_inventory(&mut self) {
    self.open = Some(GameScreen::Inventory);
  }

  /// Opens the screen `event` of `game_loop` asks for `player`, in place of any open: the search window over the holder
  /// its use met. Any other event opens none, another creature's search among them.
  pub(crate) fn take_event(&mut self, event: &GameEvent, game_loop: &GameLoop<GameState>, player: ObjectId) {
    if let GameEvent::Search(search) = event
      && search.owner == player
    {
      self.open = Some(GameScreen::search(*search, game_loop));
    }
  }

  /// Closes the screen open, letting go of what it subscribed to.
  pub(crate) fn close(&mut self) {
    self.open = None;
  }

  /// Closes the screen open where it can no longer stay: under the main menu, where `is_menu`, or gone by its own rule
  /// (`GameScreen::is_gone`).
  pub(crate) fn settle(&mut self, is_menu: bool) {
    if is_menu || self.open.as_ref().is_some_and(GameScreen::is_gone) {
      self.close();
    }
  }

  /// Creates the player's overlay of `frame`: the HUD over the actor's own view alone, and the open screen's window
  /// whatever the view, as the key that opened it is the player's. `None` with neither, and under the main menu.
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

  /// Creates the HUD: the firearm in hand from `frame`, its crosshair opened through the frame's lens, the rest from
  /// the models, the quick slots from what the player `carried`; each part only while it shows.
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
