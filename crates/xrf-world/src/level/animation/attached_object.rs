use std::sync::Arc;

use xrf_math::glam::Mat4;
use xrf_renderer::StaticObjectProxy;
use xrf_renderer_core::ProxyHandle;

/// An object standing in a level's scene that hangs from a bone of another, `item_transform = parent * bone * offset`
/// as X-Ray places a hud item on its hands: the bone, the offset from it, and the transform last posted.
pub(crate) struct AttachedObject {
  pub(crate) parent: ProxyHandle<StaticObjectProxy>,
  pub(crate) bone: Arc<str>,
  /// From the bone, in renderer space.
  pub(crate) offset: Mat4,
  /// The bone's index in the parent's skeleton once found; none while its skeleton is read or without such a bone.
  pub(crate) index: Option<usize>,
  /// Where it was last placed; none before its first, which teleports it there.
  pub(crate) placed: Option<Mat4>,
}

impl AttachedObject {
  pub(crate) fn new(parent: ProxyHandle<StaticObjectProxy>, (bone, offset): (&Arc<str>, Mat4)) -> Self {
    Self {
      parent,
      bone: Arc::clone(bone),
      offset,
      index: None,
      placed: None,
    }
  }

  /// Whether it hangs from the same bone of the same parent.
  pub(crate) fn is_same_bone(&self, parent: ProxyHandle<StaticObjectProxy>, bone: &str) -> bool {
    self.parent == parent && *self.bone == *bone
  }
}
