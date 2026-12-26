use xrf_renderer_core::{GraphTexture, PassParameters, StorageArray, StorageArrayMut};

/// Bindings that size the glass copy's dispatch: the cull's early and late draw arguments, whose glass lists tell
/// whether any glass draws, the frame whose size the copy covers, and the dispatch written.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 0)]
pub(crate) struct GlassCopyDispatchParameters {
  #[storage]
  pub early: StorageArray<u32>,
  #[storage]
  pub late: StorageArray<u32>,
  #[texture(d2, float)]
  pub scene: GraphTexture,
  #[storage]
  pub dispatch: StorageArrayMut<u32>,
}
