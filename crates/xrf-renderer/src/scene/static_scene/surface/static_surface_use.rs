use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// What a resolved surface is drawn as: its row among the scene's surfaces, its class and material type, and the
/// surface passes it takes part in, a bit each.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSurfaceUse {
  pub surface: u32,
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
  /// Whether it stands still in the wind (`StaticSurface::IS_STILL`).
  pub is_still: bool,
  pub passes: u32,
}

impl StaticSurfaceUse {
  /// The material type it is drawn by on a mesh of `layout`: cut out on a swaying tree it is foliage, whatever its
  /// surface resolved to: a leaf's card is marched by no height. A tree that stands still is a model stored as one, a
  /// vehicle or a wreck.
  pub(crate) fn get_material_type(&self, layout: StaticLayout) -> StaticMaterialType {
    if layout == StaticLayout::Tree && self.class == StaticClass::CutOut && !self.is_still {
      StaticMaterialType::Foliage
    } else {
      self.material_type
    }
  }
}
