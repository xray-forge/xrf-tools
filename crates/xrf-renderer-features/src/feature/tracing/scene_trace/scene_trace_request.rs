use crate::feature::tracing::scene_trace::requests::trace_request_handles::TraceRequestHandles;

/// List of rays for the scene pass to trace, and the labels of its two passes: the copy of the dispatch out of its
/// head, then the trace.
#[derive(Clone, Copy)]
pub(crate) struct SceneTraceRequest {
  pub dispatch_label: &'static str,
  pub trace_label: &'static str,
  pub handles: TraceRequestHandles,
}
