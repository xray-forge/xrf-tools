/// Value a panel's drag values and sliders hold across builds: the one held in the last build, shown instead of the
/// control's value, and the one held in this build. Only a control drawn in a build keeps its value for the next, so a
/// drag never outlives its control: shut away in a closed section or gone, a control is drawn from its value.
#[derive(Debug, Default)]
pub(crate) struct DevtoolsDragState {
  /// Value held in the last build.
  last: Option<DevtoolsDragged>,
  /// Value held in this build.
  next: Option<DevtoolsDragged>,
}

impl DevtoolsDragState {
  /// Starts a panel's build: the value held in the last one becomes the one shown, and none is held until a control
  /// holds one again.
  pub(crate) fn begin_build(&mut self) {
    self.last = self.next.take();
  }

  /// Returns the value the control under `key` held in the last build, if it was the one held.
  pub(crate) fn get_held(&self, key: &str) -> Option<f32> {
    self.last.as_ref().filter(|held| held.key == key).map(|held| held.value)
  }

  /// Keeps `value` as held by the control under `key` in this build.
  pub(crate) fn hold(&mut self, key: &str, value: f32) {
    self.next = Some(DevtoolsDragged {
      key: key.to_owned(),
      value,
    });
  }
}

/// Value a panel drag value or slider holds while dragged or typed, keyed by it.
#[derive(Debug)]
struct DevtoolsDragged {
  key: String,
  value: f32,
}
