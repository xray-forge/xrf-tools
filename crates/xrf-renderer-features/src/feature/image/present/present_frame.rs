use xrf_renderer_contract::{RenderDebugView, RenderRect};

/// Inputs of one frame's present: the debug view, the viewport's rectangle and scale, and how its scene was drawn.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PresentFrame {
  pub view: RenderDebugView,
  pub output: RenderRect,
  /// Device pixels per CSS pixel of the viewport's layout (`RenderViewport::get_scale`).
  pub scale: f32,
  /// Whether the scene was upscaled into the output.
  pub is_upscaled: bool,
  /// Whether ambient occlusion was drawn this frame; the next field tells whether indirect light was gathered.
  pub is_occluded: bool,
  pub is_indirect: bool,
  /// Drawn pixels per side of a traced reflection pixel; `None` when reflections are not traced.
  pub reflection_ratio: Option<u32>,
  /// Colour of the selection's outline; `None` for no outline.
  pub selection: Option<[f32; 3]>,
  /// Whether the separable bloom is added.
  pub is_bloomed: bool,
  /// Fade to black, from 0 for none to 1 for full.
  pub fade: f32,
}
