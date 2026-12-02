//! Interfaces shared by drawable kinds beside the static scene: kind keys, G-buffer draws, shadow casting, view
//! top-level instances and trace bindings. The static scene keeps its fixed and swaying casters, cull depth and trace
//! top level; its movable objects form their own kind.

pub(crate) mod casters;
pub(crate) mod draw;
pub(crate) mod drawable_kind;
pub(crate) mod drawable_kind_traced;
pub(crate) mod drawable_kinds;
pub(crate) mod drawable_trace_instance;
pub(crate) mod movable;
