//! Actions on a particle's own motion: moving it, holding its position, and keeping its speed in bounds.

pub(crate) mod particle_action_copy_vertex;
pub(crate) mod particle_action_damping;
pub(crate) mod particle_action_move;
pub(crate) mod particle_action_restore;
pub(crate) mod particle_action_speed_limit;
