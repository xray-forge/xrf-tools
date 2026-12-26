/// Handle of a frame graph's texture, transient or imported.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GraphTexture {
  pub(crate) index: u32,
}

impl GraphTexture {
  pub(crate) fn new(index: usize) -> Self {
    Self { index: index as u32 }
  }

  pub(crate) fn get_index(self) -> usize {
    self.index as usize
  }
}
