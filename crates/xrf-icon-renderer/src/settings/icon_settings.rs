use xrf_item::{ItemCategory, ItemCells, VANILLA_ICON_CELL_SIZE};
use xrf_math::Sphere;
use xrf_renderer_contract::{
  RENDER_OBJECT_DEFAULT_SETTLE_FRAMES, RENDER_OBJECT_DEFAULT_SUPERSAMPLING, RenderObjectCapture, RenderObjectLook,
};

use crate::settings::{IconPreset, IconView};

/// Everything that decides an icon beside the model and the cells it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSettings {
  pub view: IconView,
  pub look: RenderObjectLook,
  /// Pixels a cell is drawn with on each side.
  pub density: u32,
}

impl IconSettings {
  /// Pixels a cell is offered to be drawn with: what the game's own sheet holds, and multiples of it.
  pub const DENSITIES: [u32; 3] = [
    VANILLA_ICON_CELL_SIZE,
    Self::DEFAULT_DENSITY,
    VANILLA_ICON_CELL_SIZE * 4,
  ];

  /// Pixels a cell is drawn with unless asked otherwise: twice the game's own sheet, sharp on a screen of any size in
  /// use.
  pub const DEFAULT_DENSITY: u32 = VANILLA_ICON_CELL_SIZE * 2;

  /// How an item of `category` is drawn where nothing says otherwise.
  pub fn of_category(category: ItemCategory, density: u32) -> Self {
    Self {
      view: IconView::of_category(category),
      look: IconPreset::Neutral.get_look(),
      density,
    }
  }

  /// The picture to ask the renderer for: `cells` of these settings, of a model drawn within `sphere`.
  pub fn to_capture(self, cells: ItemCells, sphere: &Sphere) -> RenderObjectCapture {
    let IconView {
      yaw,
      pitch,
      roll,
      field_of_view,
      margin,
    } = self.view;

    RenderObjectCapture {
      center: [sphere.center.x, sphere.center.y, sphere.center.z],
      radius: sphere.radius,
      yaw,
      pitch,
      roll,
      field_of_view,
      time: 0.0,
      width: cells.columns * self.density,
      height: cells.rows * self.density,
      margin,
      supersampling: RENDER_OBJECT_DEFAULT_SUPERSAMPLING,
      settle_frames: RENDER_OBJECT_DEFAULT_SETTLE_FRAMES,
      look: self.look,
    }
  }
}
