use xrf_game_world::Store;

use crate::stamina::stamina::Stamina;
use crate::stamina::stamina_config::StaminaConfig;
use crate::stamina::stamina_exertion::StaminaExertion;
use crate::stamina::stamina_loss::StaminaLoss;

/// What a vitals step reads and writes: the stamina settings, the world's stamina rows, what bodies did this tick and
/// what hits took, and the tick the rows change on.
pub struct VitalsContext<'a> {
  pub config: &'a StaminaConfig,
  pub stamina: &'a mut Store<Stamina>,
  pub exertions: &'a [StaminaExertion],
  pub losses: &'a [StaminaLoss],
  pub tick: u64,
}
