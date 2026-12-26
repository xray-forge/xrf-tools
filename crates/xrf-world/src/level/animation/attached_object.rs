use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderObject;
use xrf_renderer_core::ProxyHandle;

/// Object of a level's scene attached to a bone of another, placed by `parent * bone * offset` as X-Ray places a hud
/// item on its hands.
pub(crate) struct AttachedObject {
  pub(crate) parent: ProxyHandle<RenderObject>,
  pub(crate) bone: Arc<str>,
  /// Offset from the bone, in renderer space.
  pub(crate) offset: Mat4,
  /// Bone index in the parent's skeleton; `None` while the skeleton is read or when it has no such bone.
  pub(crate) index: Option<usize>,
  /// Transform last posted; `None` before the first, which teleports the object.
  pub(crate) placed: Option<Mat4>,
}

impl AttachedObject {
  pub(crate) fn new(parent: ProxyHandle<RenderObject>, bone: &Arc<str>, offset: Mat4) -> Self {
    Self {
      parent,
      bone: Arc::clone(bone),
      offset,
      index: None,
      placed: None,
    }
  }

  /// Returns whether the object is attached to this bone of this parent.
  pub(crate) fn is_same_bone(&self, parent: ProxyHandle<RenderObject>, bone: &str) -> bool {
    self.parent == parent && *self.bone == *bone
  }
}
