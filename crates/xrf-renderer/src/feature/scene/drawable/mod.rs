//! Drawable kinds beside the static scene: their keys, G-buffer draws, shadow casters and trace instances. Movable
//! objects of the static scene are a kind of their own.

pub(crate) mod casters;
pub(crate) mod draw;
pub(crate) mod drawable_kind;
pub(crate) mod drawable_kind_traced;
pub(crate) mod drawable_kinds;
pub(crate) mod drawable_trace_instance;
pub(crate) mod movable;
