use xrf_game_state::{GameConditionModel, GameHandFrame, GameQuickModel, GameWeaponModel};

use crate::hud::game_hud_part::GameHudPart;
use crate::hud::game_hud_visibility::GameHudVisibility;

/// What the HUD shows: the drawn firearm as the frame holds it and as its model counts its rounds, the player's
/// condition and its quick slots naming a section.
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
  /// Leaves out what `visibility` hides of it: the crosshair, and as the indicators the readout, condition and quick
  /// slots.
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
