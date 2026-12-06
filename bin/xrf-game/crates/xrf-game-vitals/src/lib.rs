#![doc = include_str!("../README.md")]

pub(crate) mod stamina;

#[cfg(test)]
mod tests;

pub use crate::stamina::stamina::Stamina;
pub use crate::stamina::stamina_activity::StaminaActivity;
pub use crate::stamina::stamina_config::StaminaConfig;
pub use crate::stamina::stamina_load::StaminaLoad;
