//! The light baker: its input, quality, backends, result and report.

pub(crate) mod light_backend;
pub(crate) mod light_bake;
pub(crate) mod light_bake_input;
pub(crate) mod light_bake_result;
pub(crate) mod light_bake_stats;
pub(crate) mod light_baked;
pub(crate) mod light_baker;
#[cfg(feature = "gpu")]
pub(crate) mod light_gpu;
pub(crate) mod light_quality;
