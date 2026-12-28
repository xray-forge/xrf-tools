use serde::{Deserialize, Serialize};

use crate::overlay::render_overlay_segment::RenderOverlaySegment;

/// Helper drawn over a viewport's frame, unlit and in its raw colours.
///
/// Sizes are in CSS pixels, scaled by `RenderViewportLayout::scale`, so they look alike on every display. The far plane
/// does not clip overlays.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RenderOverlay {
  /// Line segments in renderer space, `width` CSS pixels wide, with a colour at each end.
  Lines {
    segments: Vec<RenderOverlaySegment>,
    width: f32,
    /// Whether the scene hides lines behind it.
    is_depth_tested: bool,
  },
  /// Filled triangles in renderer space, seen from both sides, drawn under the other overlays and hidden by the scene
  /// in front of them. Those that lie on a surface show whole.
  Triangles {
    triangles: Vec<[[f32; 3]; 3]>,
    color: [f32; 3],
    /// Share of the frame behind them they cover, from 0 to 1.
    opacity: f32,
  },
  /// Disc in the sky at the light's position, `size` CSS pixels across.
  Sun { color: [f32; 3], size: f32 },
  /// Points in renderer space, drawn as discs `size` CSS pixels across.
  Points {
    positions: Vec<[f32; 3]>,
    color: [f32; 3],
    size: f32,
    /// Whether the scene hides points behind it.
    is_depth_tested: bool,
  },
  /// Bones of every skinned model in its current pose, as segments `width` CSS pixels wide.
  Skeleton {
    color: [f32; 3],
    width: f32,
    /// Whether the scene hides bones behind it.
    is_depth_tested: bool,
  },
}
