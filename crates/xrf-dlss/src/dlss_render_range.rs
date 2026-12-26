/// Render sizes a DLSS feature accepts, in pixels, both ends included.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DlssRenderRange {
  pub min: (u32, u32),
  pub max: (u32, u32),
}

impl DlssRenderRange {
  /// Returns whether `render` is within the range on both axes.
  pub fn contains(self, render: (u32, u32)) -> bool {
    (self.min.0..=self.max.0).contains(&render.0) && (self.min.1..=self.max.1).contains(&render.1)
  }
}

#[cfg(test)]
mod tests {
  use super::DlssRenderRange;

  #[test]
  fn holds_both_ends_and_each_side_alone() {
    let range: DlssRenderRange = DlssRenderRange {
      min: (960, 540),
      max: (1920, 1080),
    };

    assert!(range.contains((960, 540)));
    assert!(range.contains((1920, 1080)));
    assert!(!range.contains((959, 800)));
    assert!(!range.contains((1280, 1081)));
  }
}
