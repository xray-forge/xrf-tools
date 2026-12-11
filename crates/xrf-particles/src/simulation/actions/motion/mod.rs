//! Actions on a particle's own motion: moving it, holding its position, and keeping its speed in bounds.

pub(crate) mod copy_vertex_action;
pub(crate) mod damping_action;
pub(crate) mod move_action;
pub(crate) mod restore_action;
pub(crate) mod speed_limit_action;
