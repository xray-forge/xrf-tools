//! The corner nodes' covers: the nodes each reaches, its rays aimed at them, and what traces and sums those.

pub(crate) mod ai_cover_aim;
pub(crate) mod ai_cover_backend;
pub(crate) mod ai_cover_query;
pub(crate) mod ai_cover_ray;
pub(crate) mod ai_cover_sector;
pub(crate) mod ai_cover_tracing;
#[cfg(feature = "gpu")]
pub(crate) mod gpu;
