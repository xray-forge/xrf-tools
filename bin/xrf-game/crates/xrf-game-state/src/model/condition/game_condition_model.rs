use crate::model::condition::game_effect_model::GameEffectModel;

/// Player condition as the HUD's bars show it (`CUIHudStatesWnd`).
#[derive(Clone, Debug, PartialEq)]
pub struct GameConditionModel {
  /// Health and stamina (`GetfHealth`, `GetPower`), from 0 to 1.
  pub health: f32,
  pub power: f32,
  /// Current satiety and radiation, from 0 to 1.
  pub satiety: f32,
  pub radiation: f32,
  /// Bleeding speed (`BleedingSpeed`): summed wound sizes times the bleeding factor.
  pub bleeding: f32,
  /// Lasting effects on the player, oldest first.
  pub effects: Vec<GameEffectModel>,
}
