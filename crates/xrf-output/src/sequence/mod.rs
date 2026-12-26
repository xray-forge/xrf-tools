//! Ordered output of parallel work.

pub(crate) mod output_sequence;
pub(crate) mod output_slot;

pub use crate::sequence::output_sequence::OutputSequence;
pub use crate::sequence::output_slot::OutputSlot;
