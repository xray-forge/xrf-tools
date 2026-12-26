use std::sync::Arc;

/// Shows or hides a bone of a skinned visual and every bone under it, as a recursive `LL_SetBoneVisible` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoneVisibility {
  /// Bone name, matched ignoring case.
  pub bone: Arc<str>,
  pub is_visible: bool,
}
