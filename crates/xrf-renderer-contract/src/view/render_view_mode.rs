use serde::{Deserialize, Serialize};

use crate::view::output::render_debug_view::RenderDebugView;
use crate::view::render_surface_color::RenderSurfaceColor;

/// Shading of a view: lighting, wireframe, surface colours, normal maps and debug views.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderViewMode {
  /// Whether the scene is lit; when off its raw albedo shows.
  pub is_lit: bool,
  /// Whether static surfaces are drawn as the edges of their triangles.
  pub is_wireframe: bool,
  /// Source of the surfaces' albedo colour: textures, clay or a tint of their shader.
  pub surface_color: RenderSurfaceColor,
  /// Whether bump textures change the surfaces' normals.
  pub is_normal_mapped: bool,
  /// Picture the viewport shows: the finished frame, or a debug view.
  pub debug_view: RenderDebugView,
  /// Whether a spot meter reads the light at the view's centre into the frame reports.
  pub is_metered: bool,
}

impl Default for RenderViewMode {
  fn default() -> Self {
    Self {
      is_lit: true,
      is_wireframe: false,
      surface_color: RenderSurfaceColor::Textured,
      is_normal_mapped: true,
      debug_view: RenderDebugView::Final,
      is_metered: false,
    }
  }
}
