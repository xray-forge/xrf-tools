use xrf_game_state::{GameConditionModel, GameHandFrame, GameQuickModel, GameWeaponModel};

use crate::hud::game_hud_part::GameHudPart;
use crate::hud::game_hud_visibility::GameHudVisibility;

/// Input of the HUD: the drawn firearm with its rounds, the player's condition and the quick slots in use.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GameHudFrame<'a> {
  pub(crate) hand: Option<&'a GameHandFrame>,
  pub(crate) weapon: Option<&'a GameWeaponModel>,
  pub(crate) condition: Option<&'a GameConditionModel>,
  pub(crate) quick: &'a [GameQuickModel],
  /// Whether the crosshair of the drawn firearm is hidden.
  pub(crate) is_crosshair_hidden: bool,
}

impl GameHudFrame<'_> {
  /// Removes the parts `visibility` hides; the indicators are the readout, the condition and the quick slots.
  pub(crate) fn leave_hidden(mut self, visibility: &GameHudVisibility) -> Self {
    self.is_crosshair_hidden = !visibility.is_shown(GameHudPart::Crosshair);

    if !visibility.is_shown(GameHudPart::Indicators) {
      self.weapon = None;
      self.condition = None;
      self.quick = &[];
    }

    self
  }
}
