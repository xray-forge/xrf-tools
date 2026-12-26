//! Loads that wait on others: nodes, their inputs, and the continuations that queue a load once every input settled.

pub(crate) mod load_cell;
pub(crate) mod load_node;
pub(crate) mod load_prerequisite;
pub(crate) mod load_producer;
pub(crate) mod pending_load;
