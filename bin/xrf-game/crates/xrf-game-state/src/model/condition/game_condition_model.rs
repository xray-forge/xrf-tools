use crate::model::condition::game_effect_model::GameEffectModel;

/// The player's condition as the HUD's bars show it, as `CUIHudStatesWnd` reads the actor: health and stamina, satiety
/// and radiation, whether it bleeds, and the lasting effects on it.
#[derive(Clone, Debug, PartialEq)]
pub struct GameConditionModel {
  /// Health and stamina (`GetfHealth`, `GetPower`), from 0 to 1.
  pub health: f32,
  pub power: f32,
  /// Satiety and radiation, the stored attributes' current values, from 0 to 1.
  pub satiety: f32,
  pub radiation: f32,
  /// What its wounds bleed by (`BleedingSpeed`), the summed sizes by its bleeding factor.
  pub bleeding: f32,
  /// The lasting effects on the player, in the order put on.
  pub effects: Vec<GameEffectModel>,
}
