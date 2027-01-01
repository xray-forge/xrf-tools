// Alpha test shared by every pass that draws a cut-out surface into the G-buffer.

// Returns the mip for a texture of `size` texels from its coordinate's derivatives, by the footprint's longer side.
fn footprint_mip(size: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
  return 0.5 * log2(max(max(dot(dx * size, dx * size), dot(dy * size, dy * size)), 1e-8));
}

// Relative rise of a cut-out's alpha for each mip below its top, so blades that minification averages with their gaps
// keep their coverage.
//
// Measured under DLAA with wind against a converged reference, 1 lowers the error by 5 to 8% and the flicker by 4 to
// 12%. At 0.25 the plants still thin out, and 2 adds little.
const CUT_OUT_MIP_LIFT: f32 = 1.0;

// Returns whether a cut-out texel read at `mip` is cut, its alpha raised by `CUT_OUT_MIP_LIFT`.
fn is_alpha_cut_at(alpha: f32, mip: f32, reference: f32) -> bool {
  return alpha * (1.0 + CUT_OUT_MIP_LIFT * max(0.0, mip)) <= reference;
}

// Returns whether a cut-out texel is cut, taking its mip from the texture's `size` in texels and the coordinate's
// derivatives.
fn is_alpha_cut(alpha: f32, size: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, reference: f32) -> bool {
  return is_alpha_cut_at(alpha, footprint_mip(size, dx, dy), reference);
}
