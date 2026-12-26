use std::time::{Duration, Instant};

use crate::host::weather::render_sky_textures::RenderSkyTextures;
use crate::host::world::view::render_view_sequence_capture::RenderViewSequenceCapture;
use crate::view::render_view_options::RenderViewOptions;

/// State that the renderer gives the world to advance a viewport.
pub struct RenderViewInput<'a> {
  pub now: Instant,
  /// Time since the last frame.
  pub delta: Duration,
  /// Height of the viewport in CSS pixels, against which an orbit drag is measured.
  pub height: f32,
  pub options: &'a RenderViewOptions,
  /// Requests for the weather's sky textures, made before they are drawn.
  pub skies: &'a mut dyn RenderSkyTextures,
  /// Sequence drawn at its own times this frame, or `None` when the frame follows the normal clock.
  pub sequence: Option<RenderViewSequenceCapture>,
}
