use std::sync::Arc;

use xrf_visual::ObjectLight;

/// Light that an object gives, with the visual whose bone it hangs on; `None` for an object without one.
///
/// Equal lights compare by pointer before content, so share one `Arc` per light.
#[derive(Clone, Debug)]
pub struct WorldObjectLight {
  pub light: Arc<ObjectLight>,
  pub visual: Option<Arc<str>>,
}

impl PartialEq for WorldObjectLight {
  fn eq(&self, other: &Self) -> bool {
    (Arc::ptr_eq(&self.light, &other.light) || self.light == other.light) && self.visual == other.visual
  }
}
