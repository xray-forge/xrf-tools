use xrf_renderer_core::{PassParameters, StorageArray, StorageArrayMut};

use crate::feature::tracing::scene_trace::requests::trace_request::TraceRequest;

/// Rays of a request list and its head for the scene pass (`cs_scene`), which also updates the head's wait. Group 5,
/// empty for the water's every-pixel rays.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 5)]
pub(crate) struct SceneListParameters {
  #[storage]
  pub trace_requests: StorageArray<TraceRequest>,
  #[storage]
  pub trace_request_head: StorageArrayMut<u32>,
}
