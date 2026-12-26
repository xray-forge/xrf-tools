/// Label and size of a graph buffer; the graph gathers its usage from the accesses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GraphBufferDescriptor {
  pub label: &'static str,
  pub size: u64,
}

impl GraphBufferDescriptor {
  pub fn new(label: &'static str, size: u64) -> Self {
    Self { label, size }
  }
}
