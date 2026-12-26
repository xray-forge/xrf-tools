use xrf_item::ItemCells;
use xrf_math::Sphere;
use xrf_renderer_contract::{
  RENDER_OBJECT_DEFAULT_SETTLE_FRAMES, RENDER_OBJECT_DEFAULT_SUPERSAMPLING, RenderObjectCapture, RenderObjectLook,
};

use crate::settings::{IconQuality, IconView};

/// Settings that decide an icon besides its model and cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSettings {
  pub view: IconView,
  pub look: RenderObjectLook,
  pub quality: IconQuality,
}

impl IconSettings {
  /// Returns the capture to request for a model within `sphere`, over `cells`.
  pub fn to_capture(self, cells: ItemCells, sphere: &Sphere) -> RenderObjectCapture {
    let IconView {
      yaw,
      pitch,
      roll,
      field_of_view,
      margin,
    } = self.view;
    let IconQuality {
      density,
      texture_filtering,
      ..
    } = self.quality;

    RenderObjectCapture {
      center: [sphere.center.x, sphere.center.y, sphere.center.z],
      radius: sphere.radius,
      yaw,
      pitch,
      roll,
      field_of_view,
      time: 0.0,
      width: cells.columns * density,
      height: cells.rows * density,
      margin,
      supersampling: RENDER_OBJECT_DEFAULT_SUPERSAMPLING,
      settle_frames: RENDER_OBJECT_DEFAULT_SETTLE_FRAMES,
      texture_filtering,
      look: self.look,
    }
  }
}
