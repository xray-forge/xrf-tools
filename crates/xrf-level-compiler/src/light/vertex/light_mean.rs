/// The mean of what the faces sharing a vertex give it.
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

  /// The mean, 0 where nothing was added.
  pub(crate) fn get(&self) -> f32 {
    self.sum / self.count.max(1) as f32
  }
}
