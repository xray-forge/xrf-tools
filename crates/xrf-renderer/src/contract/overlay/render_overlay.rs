use serde::{Deserialize, Serialize};

use crate::contract::overlay::render_overlay_segment::RenderOverlaySegment;

/// A helper drawn over a viewport's frame, unlit, as the raw colours it names. Sizes are CSS pixels, which the
/// viewport's layout scale (`RenderViewportLayout::scale`) turns into device pixels, so they read alike on every
/// display; the far plane leaves them whole, so they show from as far as the scene is seen.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RenderOverlay {
  /// Line segments in renderer space, `width` CSS pixels wide, each with a colour at either end.
  Lines {
    segments: Vec<RenderOverlaySegment>,
    width: f32,
    /// Whether what the scene draws in front hides them.
    is_depth_tested: bool,
  },
  /// A disc in the sky where the light comes from, `size` CSS pixels across, following the camera and the lighting.
  Sun { color: [f32; 3], size: f32 },
  /// Points in renderer space, drawn as discs of one colour `size` CSS pixels across wherever they stand.
  Points {
    positions: Vec<[f32; 3]>,
    color: [f32; 3],
    size: f32,
    /// Whether what the scene draws in front hides them.
    is_depth_tested: bool,
  },
  /// Every skinned model's bones as segments `width` CSS pixels wide, child to parent, following its pose.
  Skeleton {
    color: [f32; 3],
    width: f32,
    /// Whether what the scene draws in front hides them.
    is_depth_tested: bool,
  },
}
