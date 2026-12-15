//! The models presentation subscribes to beside the frame (`GameLoop::subscribe`): the player's drawn firearm and
//! condition for the HUD, an owner's inventory and a holder searched for their windows. Each read keys its model by
//! the registry tables' stamps and the store rows' change ticks it is built from, so the loop builds it again only
//! once one of them moved.

pub(crate) mod condition;
pub(crate) mod game_model_key;
pub(crate) mod inventory;
pub(crate) mod search;
pub(crate) mod weapon;
