use xrf_renderer_core::{GraphBuffer, StorageArray, StorageArrayMut};

use crate::feature::tracing::scene_trace::requests::scene_list_parameters::SceneListParameters;
use crate::feature::tracing::scene_trace::requests::trace_request_parameters::TraceRequestParameters;

/// Request list imported into a frame's graph and emptied for the frame.
#[derive(Clone, Copy)]
pub(crate) struct TraceRequestHandles {
  pub requests: GraphBuffer,
  pub head: GraphBuffer,
  pub dispatch: GraphBuffer,
  pub wait: GraphBuffer,
}

impl TraceRequestHandles {
  /// Returns the bindings of the pass that lists rays.
  pub(crate) fn to_listed(self) -> TraceRequestParameters {
    TraceRequestParameters {
      trace_requests: StorageArrayMut::new(self.requests),
      trace_request_head: StorageArrayMut::new(self.head),
      trace_request_waits: StorageArray::new(self.wait),
    }
  }

  /// Returns the bindings by which the scene pass reads the requests and updates their head's wait.
  pub(crate) fn to_read(self) -> SceneListParameters {
    SceneListParameters {
      trace_requests: StorageArray::new(self.requests),
      trace_request_head: StorageArrayMut::new(self.head),
    }
  }
}
