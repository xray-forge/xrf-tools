use xrf_game_state::{GameConditionModel, GameHandFrame, GameQuickModel, GameWeaponModel};

/// What the HUD shows: the drawn firearm as the frame holds it and as its model counts its rounds, the player's
/// condition and its quick slots naming a section.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GameHudFrame<'a> {
  pub(crate) hand: Option<&'a GameHandFrame>,
  pub(crate) weapon: Option<&'a GameWeaponModel>,
  pub(crate) condition: Option<&'a GameConditionModel>,
  pub(crate) quick: &'a [GameQuickModel],
}
