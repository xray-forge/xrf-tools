use std::time::Duration;

use xrf_game_attributes::{AttributeRegistry, CreatureAttributeChange, CreatureAttributes};
use xrf_game_world::{Online, Store};

use crate::metabolism::metabolism_config::MetabolismConfig;
use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_exertion::StaminaExertion;
use crate::stamina::stamina_loss::StaminaLoss;

/// What a vitals step reads and writes: the stamina and metabolism settings, the attributes the game knows and each
/// creature's row of them, whose satiety and alcohol it changes and whose modifiers change its rates, the world's
/// stamina rows, what bodies did this tick, what hits took and the tick's instant attribute changes, the game time the tick covers, and the tick the rows
/// change on.
pub struct VitalsContext<'a> {
  pub config: &'a StaminaConfig,
  pub metabolism: &'a MetabolismConfig,
  pub registry: &'a AttributeRegistry,
  pub attributes: &'a mut Store<CreatureAttributes, Online>,
  pub stamina: &'a mut Store<Stamina, Online>,
  pub exertions: &'a [StaminaExertion],
  pub losses: &'a [StaminaLoss],
  pub changes: &'a [CreatureAttributeChange],
  pub game_step: Duration,
  pub tick: u64,
}
