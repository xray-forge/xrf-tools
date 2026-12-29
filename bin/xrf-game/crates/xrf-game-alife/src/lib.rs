#![doc = include_str!("../README.md")]

pub(crate) mod alife;
pub(crate) mod alife_context;
pub(crate) mod alife_state;
pub(crate) mod alife_status;
pub(crate) mod entity;
pub(crate) mod events;
pub(crate) mod hooks;
pub(crate) mod schedule;
pub(crate) mod settings;
pub(crate) mod switch;

#[cfg(test)]
mod tests;

pub use crate::alife::Alife;
pub use crate::alife_context::AlifeContext;
pub use crate::alife_state::AlifeState;
pub use crate::alife_status::AlifeStatus;
pub use crate::entity::alife_part::AlifePart;
pub use crate::entity::alife_schedule_rule::AlifeScheduleRule;
pub use crate::entity::alife_switching::AlifeSwitching;
pub use crate::events::alife_event::AlifeEvent;
pub use crate::hooks::alife_hooks::{AlifeHooks, AlifeListener, AlifeSwitchGuard};
pub use crate::schedule::alife_schedule::AlifeSchedule;
pub use crate::schedule::alife_schedule_report::AlifeScheduleReport;
pub use crate::settings::alife_settings::AlifeSettings;
pub use crate::switch::alife_switch::AlifeSwitch;
pub use crate::switch::alife_switch_direction::AlifeSwitchDirection;
pub use crate::switch::alife_switch_report::AlifeSwitchReport;
