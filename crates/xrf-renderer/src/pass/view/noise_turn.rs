/// Per-frame offsets of the noise that rotates per-pixel samples, cycling over a number of frames, by the R2 sequence
/// or by interleaved gradient noise.
pub(crate) struct NoiseTurn;

impl NoiseTurn {
  /// Steps of the R2 sequence (Roberts, 2018), the plastic number's reciprocal and its square; `R2_STEPS` in
  /// `common/noise`.
  pub(crate) const R2_STEPS: [f32; 2] = [0.754_877_7, 0.569_840_3];

  /// Step between frames of interleaved gradient noise (Jimenez), in pixels.
  pub(crate) const GRADIENT_STEP: f32 = 5.588_238;

  /// Default cycle of a pass's noise, in frames.
  pub(crate) const FRAMES: u32 = 64;

  /// Returns the R2 offset of `frame` on both axes, from 0 to 1, repeating every `frames`.
  pub(crate) fn get_r2(frame: u32, frames: u32) -> [f32; 2] {
    let turn: f32 = (frame % frames) as f32;

    [(turn * Self::R2_STEPS[0]).fract(), (turn * Self::R2_STEPS[1]).fract()]
  }

  /// Returns the pixel offset of `frame` for interleaved gradient noise, repeating every `frames`.
  pub(crate) fn get_gradient(frame: u32, frames: u32) -> f32 {
    (frame % frames) as f32 * Self::GRADIENT_STEP
  }
}
