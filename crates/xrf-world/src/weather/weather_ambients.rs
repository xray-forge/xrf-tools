use xrf_environment::WeatherPlayedKeyframe;

/// Ambients named by the two keyframes being blended (`ambient`), with the blend weight.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct WeatherAmbients {
  pub names: [Option<String>; 2],
  /// Blend weight, `CurrentEnv->weight`: zero at the first keyframe, one at the second.
  pub weight: f32,
}

impl WeatherAmbients {
  /// Creates the ambients of a pair of keyframes at blend weight `weight`.
  pub(crate) fn of([a, b]: &[WeatherPlayedKeyframe; 2], weight: f32) -> Self {
    Self {
      names: [a.descriptor.ambient.clone(), b.descriptor.ambient.clone()],
      weight,
    }
  }

  /// Picks the ambient of one frame, `Current[data_set]->env_ambient`.
  ///
  /// It is the first keyframe's while `chance`, in `[0, 1)`, is below the remaining weight, else the second's.
  pub(crate) fn pick(&self, chance: f32) -> Option<&str> {
    self.names[usize::from(chance >= 1.0 - self.weight)].as_deref()
  }

  /// Returns whether both keyframes name the same ambient, so that no random pick is needed.
  pub(crate) fn is_settled(&self) -> bool {
    self.names[0] == self.names[1]
  }
}
