use xrf_math::glam::Vec4;

use crate::feature::page::present_marks::PresentMarks;
use crate::frame::targets::screen_tiles::ScreenTiles;

/// Values set by other units this frame for the present pass.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PresentInputs {
  pub is_upscaled: bool,
  /// RCAS's sharpness of the shown image, or zero when it is not sharpened by the present pass.
  pub sharpness: f32,
  pub is_occluded: bool,
  pub is_indirect: bool,
  /// Drawn pixels per side of a traced reflection pixel, while reflections are traced.
  pub reflection_ratio: Option<u32>,
  /// Tiles in which the frame is distorted.
  pub distortion: ScreenTiles,
  pub selection_color: Option<[f32; 3]>,
  pub marks: PresentMarks,
  pub is_engine_bloomed: bool,
  pub is_mip_chain_bloomed: bool,
  /// Whether the engine's bloom is built this frame, shown or under the mip chain; distortion blurs toward it.
  pub is_engine_built: bool,
  /// Distance in metres within which grass cards cast sun shadows; `None` when they cast none.
  pub grass_reach: Option<f32>,
  /// Display of the frame (`DisplayMode::get_display`), with its transform's lift for the metered exposure.
  pub display: Vec4,
  /// Frame number that seeds the film grain.
  pub grain_frame: u32,
  /// Fade to black, while the camera's host covers a jump.
  pub fade: f32,
}
