// Helpers shared by the present pass and the overlays drawn over it. `Present` is declared in Rust.

// Returns the drawn texel under a point of a viewport of `size` pixels whose scene is drawn at `drawn` texels.
fn to_drawn_texel(pixel: vec2<f32>, drawn: vec2<f32>, size: vec2<f32>) -> vec2<i32> {
  return vec2<i32>(clamp(floor((pixel + 0.5) * drawn / size), vec2<f32>(0.0), drawn - 1.0));
}
