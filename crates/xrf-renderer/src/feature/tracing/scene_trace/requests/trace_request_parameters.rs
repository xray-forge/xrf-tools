use xrf_renderer_core::{PassParameters, ShaderAtomicU32, StorageArray, StorageArrayMut};

use crate::feature::tracing::scene_trace::requests::trace_request::TraceRequest;

/// Bindings by which the reflections' trace lists rays for the scene pass: the requests, their head, whose count and
/// dispatch grow as requests are made, and a plain copy of the wait from the frame's start.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct TraceRequestParameters {
  #[storage]
  pub trace_requests: StorageArrayMut<TraceRequest>,
  #[storage]
  pub trace_request_head: StorageArrayMut<ShaderAtomicU32>,
  #[storage]
  pub trace_request_waits: StorageArray<u32>,
}
