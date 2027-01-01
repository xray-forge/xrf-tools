// Plane of the frame's depth about a pixel, from its neighbours' points. It follows the geometry, which the G-buffer's
// normal can leave by tens of degrees. A point carries one in `w` where something is drawn.

// Least cosine between a surface's plane and its shading normal for a shadow filter to follow the plane (60 degrees).
// Past it the plane is read across a silhouette or a wire and is no surface's.
const RECEIVER_PLANE_AGREES: f32 = 0.5;

// Returns the step from a point to the neighbour on its own surface along one axis: the drawn one, or the nearer in
// depth when both are drawn.
fn surface_step(center: vec3<f32>, before: vec4<f32>, after: vec4<f32>) -> vec3<f32> {
  let behind: vec3<f32> = center - before.xyz;
  let ahead: vec3<f32> = after.xyz - center;
  let is_ahead: bool = after.w > 0.5 && (before.w < 0.5 || abs(ahead.z) < abs(behind.z));

  return select(behind, ahead, is_ahead);
}

// Returns the eye-facing normal of the plane through a view space point and its four screen neighbours. Each axis steps
// along the point's own surface, so an edge does not tilt it.
fn surface_normal(center: vec3<f32>, left: vec4<f32>, right: vec4<f32>, up: vec4<f32>, down: vec4<f32>) -> vec3<f32> {
  let crossed: vec3<f32> = normalize(cross(surface_step(center, up, down), surface_step(center, left, right)));

  return select(crossed, -crossed, dot(crossed, center) > 0.0);
}
