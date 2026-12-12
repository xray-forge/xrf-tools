use crate::state::game_effect_frame::GameEffectFrame;

/// The player's condition as a frame shows it, for the HUD's bars, as `CUIHudStatesWnd` reads the actor: health and
/// stamina, satiety and radiation, whether it bleeds, and the lasting effects on it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameConditionFrame {
  /// Health and stamina (`GetfHealth`, `GetPower`), from 0 to 1.
  pub health: f32,
  pub power: f32,
  /// Satiety and radiation, the stored attributes' current values, from 0 to 1.
  pub satiety: f32,
  pub radiation: f32,
  /// What its wounds bleed by (`BleedingSpeed`), the summed sizes by its bleeding factor.
  pub bleeding: f32,
  /// The lasting effects on the player, in the order put on.
  pub effects: Vec<GameEffectFrame>,
}
