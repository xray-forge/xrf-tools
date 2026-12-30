//! Models presentation subscribes to beside the frame (`GameLoop::subscribe`).
//!
//! Each read keys its model by the table stamps and store row ticks it is built from, so the loop rebuilds it only when
//! one changes.

pub(crate) mod arrival;
pub(crate) mod condition;
pub(crate) mod equipment;
pub(crate) mod game_model_key;
pub(crate) mod game_rules_model_read;
pub(crate) mod inventory;
pub(crate) mod search;
pub(crate) mod weapon;
