use std::time::Duration;

use xrf_game_attributes::{AttributeRegistry, CreatureAttributeChange, CreatureAttributes};
use xrf_game_contract::StaminaExertion;
use xrf_game_world::{Online, Store};

use crate::metabolism::metabolism_config::MetabolismConfig;
use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_loss::StaminaLoss;

/// Data that a vitals step reads and writes, with the game time it covers.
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
