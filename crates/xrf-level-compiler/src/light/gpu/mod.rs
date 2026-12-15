//! The light step's points lit on the GPU: each point's shadow rays traced and its light summed there, by xrLC's rules.

pub(crate) mod light_gpu;
pub(crate) mod light_gpu_batch;
pub(crate) mod light_gpu_cluster;
pub(crate) mod light_gpu_color;
pub(crate) mod light_gpu_evaluator;
pub(crate) mod light_gpu_point;
pub(crate) mod light_gpu_source;
