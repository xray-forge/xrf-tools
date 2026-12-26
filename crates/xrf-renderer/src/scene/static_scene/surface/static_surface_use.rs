use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// Resolved surface: its row, class, material type and surface passes, one bit each.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSurfaceUse {
  pub surface: u32,
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
  /// Whether it ignores the wind (`StaticSurface::IS_STILL`).
  pub is_still: bool,
  pub passes: u32,
}

impl StaticSurfaceUse {
  /// Returns the material type on a mesh of `layout`. A cut-out surface on a swaying tree is always foliage, since a
  /// leaf is never marched by height.
  ///
  /// A tree that stands still is another model stored as a tree, such as a vehicle or a wreck.
  pub(crate) fn get_material_type(&self, layout: StaticLayout) -> StaticMaterialType {
    if layout == StaticLayout::Tree && self.class == StaticClass::CutOut && !self.is_still {
      StaticMaterialType::Foliage
    } else {
      self.material_type
    }
  }
}
