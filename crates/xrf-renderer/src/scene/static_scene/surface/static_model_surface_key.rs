use std::hash::{Hash, Hasher};

use xrf_material::Material;

/// Key that spawned models share a surface by: the whole material, so that parts drawn alike share one row.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StaticModelSurfaceKey(Material);

// A material holds no NaN, which its importers leave out, so it always equals itself.
impl Eq for StaticModelSurfaceKey {}

impl Hash for StaticModelSurfaceKey {
  /// Hashes the base alone, since few materials share one.
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.0.get_base_color_texture().hash(state);
  }
}

impl From<&Material> for StaticModelSurfaceKey {
  fn from(material: &Material) -> Self {
    Self(material.clone())
  }
}
