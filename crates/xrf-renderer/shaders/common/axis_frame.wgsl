// Two directions at right angles to a unit axis and to each other, for spreading samples about it.
struct AxisFrame {
  across: vec3<f32>,
  along: vec3<f32>,
}

// Returns the frame about a unit `axis`, its first side level unless the axis stands near the world's up.
fn axis_frame(axis: vec3<f32>) -> AxisFrame {
  let side: vec3<f32> = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(axis.y) > 0.9);
  let across: vec3<f32> = normalize(cross(axis, side));

  return AxisFrame(across, cross(axis, across));
}
