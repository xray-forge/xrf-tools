use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// What a resolved surface is drawn as: its row among the scene's surfaces, its class and material type, and the
/// surface passes it takes part in, a bit each.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSurfaceUse {
  pub surface: u32,
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
  pub passes: u32,
}
