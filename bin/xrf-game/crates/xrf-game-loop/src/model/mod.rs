//! Memoized reads of the state between ticks: a subscriber names a read, the loop rebuilds its model only when the
//! read's key or the loads put in place change, and the subscriber reads the latest model whenever it likes.

pub(crate) mod loop_model;
pub(crate) mod loop_model_read;
pub(crate) mod loop_model_slot;
pub(crate) mod loop_subscription;
