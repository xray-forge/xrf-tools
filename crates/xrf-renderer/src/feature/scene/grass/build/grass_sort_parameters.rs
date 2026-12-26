use xrf_renderer_core::{PassParameters, StorageValueMut};

/// Indirect dispatch of the grass sort, bound to `cs_arrange` alone.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct GrassSortParameters {
  #[storage]
  pub sort_dispatch: StorageValueMut<[u32; 3]>,
}
