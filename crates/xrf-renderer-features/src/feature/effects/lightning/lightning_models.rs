use crate::feature::effects::weather_model_buffers::WeatherModelBuffers;

/// Bolt models of a weather, by its own index, and an empty model for the glows' quads and for a bolt without one.
pub(crate) struct LightningModels {
  pub bolts: Vec<WeatherModelBuffers>,
  pub empty: WeatherModelBuffers,
}

impl LightningModels {
  /// Returns the model at `index`, or the empty one for `None`.
  pub(crate) fn get(&self, index: Option<usize>) -> &WeatherModelBuffers {
    index.and_then(|index| self.bolts.get(index)).unwrap_or(&self.empty)
  }
}
