// Quad drawn as two triangles: its six corners from -1 to 1, and the indices into a quad of four vertices (`QuadIB`).

const QUAD_CORNERS: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
  vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0),
  vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
);

const QUAD_INDICES: array<u32, 6> = array<u32, 6>(0u, 1u, 2u, 3u, 2u, 1u);
