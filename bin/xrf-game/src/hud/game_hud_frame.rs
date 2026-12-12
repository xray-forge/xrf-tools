use crate::state::game_condition_frame::GameConditionFrame;
use crate::state::game_frame::GameFrame;
use crate::state::game_quick_frame::GameQuickFrame;
use crate::state::game_weapon_frame::GameWeaponFrame;

/// What the HUD shows of a frame: the drawn firearm, the player's condition and its quick slots naming a section.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GameHudFrame<'a> {
  pub weapon: Option<&'a GameWeaponFrame>,
  pub condition: Option<&'a GameConditionFrame>,
  pub quick: &'a [GameQuickFrame],
}

impl<'a> GameHudFrame<'a> {
  /// The parts of `frame` the HUD shows.
  pub(crate) fn of(frame: &'a GameFrame) -> Self {
    Self {
      weapon: frame.weapon.as_ref(),
      condition: frame.condition.as_ref(),
      quick: &frame.inventory.quick,
    }
  }
}
