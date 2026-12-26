#import "common/reflection_trace"
#import "common/trace_interleave"
#import "generated/common/trace_requests"

// The list in which a pass leaves the rays it cannot answer for the scene pass (`TraceRequestParameters`, group 3). The
// surfaces' trace and the water's reflection both use it.

// Packs the screen's answer to a request's ray: the colour of `answer` weighted by its `share`, then the share.
fn trace_request_screen(answer: vec3<f32>, share: f32) -> vec2<u32> {
  return vec2<u32>(pack2x16float(answer.rg * share), pack2x16float(vec2<f32>(answer.b * share, share)));
}

// Returns the factor by which a list's pixels stretch their turns this frame so their rays fit its room
// (`keep_trace_wait`), as the head held it when the frame started.
fn trace_request_wait() -> u32 {
  return clamp(trace_request_waits[0], 1u, TRACE_REQUEST_WAIT_MOST);
}

// Lists a request, growing the scene pass's dispatch a workgroup at a time, and returns whether there was room. A pass
// whose request did not fit must keep its reflection from the frame before: the list fills in drawing order, so a
// switch to the sky would show a straight edge.
fn list_trace_request(request: TraceRequest) -> bool {
  let index: u32 = atomicAdd(&trace_request_head[0], 1u);

  if (index >= arrayLength(&trace_requests)) {
    return false;
  }

  // The first request of a workgroup grows the dispatch to that group and the head's spare one, in rows that fit one
  // dimension, as `compute_index` reads them back.
  if (index % TRACE_REQUEST_WORKGROUP == 0u) {
    let groups: u32 = index / TRACE_REQUEST_WORKGROUP + 2u;

    atomicMax(&trace_request_head[1], min(groups, TRACE_REQUEST_ROW));
    atomicMax(&trace_request_head[2], (groups + TRACE_REQUEST_ROW - 1u) / TRACE_REQUEST_ROW);
  }

  trace_requests[index] = request;

  return true;
}
