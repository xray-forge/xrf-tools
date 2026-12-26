/// One of a span buffer's parallel arrays: element `i` of every lane belongs to the same item.
#[derive(Clone, Copy, Debug)]
pub struct SpanLane {
  pub label: &'static str,
  /// Bytes per element.
  pub stride: u64,
}

impl SpanLane {
  pub const fn new(label: &'static str, stride: u64) -> Self {
    Self { label, stride }
  }
}
