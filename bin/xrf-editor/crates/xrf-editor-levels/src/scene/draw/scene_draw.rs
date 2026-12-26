use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_math::Sphere;

use crate::scene::SceneDrawDescription;

/// Drawn objects of a scene: their description for the page, and a sphere per object for the camera to frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SceneDraw {
  pub description: Arc<SceneDrawDescription>,
  /// Spheres around the drawn objects' placed boxes, in renderer space, by scene object index. An object whose library
  /// object has no mesh has none.
  pub spheres: HashMap<u32, Sphere>,
}

impl SceneDraw {
  /// Returns the sphere around the scene object at `index`, in renderer space, or `None` when it is not drawn.
  pub(crate) fn find_sphere(&self, index: u32) -> Option<Sphere> {
    self.spheres.get(&index).copied()
  }
}
