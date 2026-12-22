//! Icons drawn one after another, through a renderer their host runs or one of their own.

mod icon_renderer;
pub(crate) mod icon_renderer_sink;
mod offscreen_renderer;

pub use icon_renderer::IconRenderer;
pub use offscreen_renderer::OffscreenRenderer;
