//! Resolution of a tree's recorded statements into the values the engine would load, with their origins.
//!
//! Parents come first, then a section's base merged with its overrides, then list operations, then section deletions,
//! as in `EvaluateSection` (`Xr_ini.cpp`).

pub(crate) mod dltx_diagnostic;
pub(crate) mod dltx_field_origin;
pub(crate) mod dltx_provenance;
pub(crate) mod dltx_resolve_result;
pub(crate) mod dltx_resolver;
