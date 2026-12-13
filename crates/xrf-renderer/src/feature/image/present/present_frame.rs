use xrf_renderer_contract::{RenderDebugView, RenderRect};

/// What one frame's present shows and where: the view asked for, the viewport's rectangle it is drawn into and its
/// layout's scale, and what the scene it shows was drawn with.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PresentFrame {
  pub view: RenderDebugView,
  pub output: RenderRect,
  /// Device pixels per CSS pixel of the viewport's layout (`RenderViewport::get_scale`).
  pub scale: f32,
  /// Whether the scene was upscaled into the output.
  pub is_upscaled: bool,
  /// Whether an ambient occlusion was searched, and the indirect light gathered.
  pub is_occluded: bool,
  pub is_indirect: bool,
  /// How many pixels a side the reflections are traced at, none where they are not.
  pub reflection_ratio: Option<u32>,
  /// The selection's outline colour, none for no outline.
  pub selection: Option<[f32; 3]>,
  /// Whether the engine's bloom is added.
  pub is_bloomed: bool,
  /// How far the frame fades to black, from 0 for none to 1 whole.
  pub fade: f32,
}
