use std::sync::Arc;

/// Shows or hides a bone of a skinned visual and every bone hanging under it, as `LL_SetBoneVisible` does with its
/// recursion: what hangs from a hidden bone draws nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoneVisibility {
  /// The bone's name, found blind to case.
  pub bone: Arc<str>,
  pub is_visible: bool,
}
