/// Mean of the values added by the faces that share a vertex.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LightMean {
  sum: f32,
  count: u32,
}

impl LightMean {
  pub(crate) fn add(&mut self, value: f32) {
    self.sum += value;
    self.count += 1;
  }

  /// Returns the mean, 0 when nothing was added.
  pub(crate) fn get(&self) -> f32 {
    self.sum / self.count.max(1) as f32
  }
}
