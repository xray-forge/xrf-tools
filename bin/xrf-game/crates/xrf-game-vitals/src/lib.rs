#![doc = include_str!("../README.md")]

pub(crate) mod metabolism;
pub(crate) mod stamina;
pub(crate) mod system;

#[cfg(test)]
mod tests;

pub use crate::metabolism::metabolism_config::MetabolismConfig;
pub use crate::stamina::stamina::Stamina;
pub use crate::stamina::stamina_activity::StaminaActivity;
pub use crate::stamina::stamina_config::StaminaConfig;
pub use crate::stamina::stamina_exertion::StaminaExertion;
pub use crate::stamina::stamina_load::StaminaLoad;
pub use crate::stamina::stamina_loss::StaminaLoss;
pub use crate::stamina::worn_power_loss::WornPowerLoss;
pub use crate::system::vitals::Vitals;
pub use crate::system::vitals_context::VitalsContext;
