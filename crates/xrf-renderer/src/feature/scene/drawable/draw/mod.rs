//! G-buffer draw of a drawable kind in phases: readied before the static scene draws, culled against its depth, casters
//! built, then drawn before or after the reflections keep their depth.

pub(crate) mod drawable_kind_readied;
pub(crate) mod drawable_kind_source;
