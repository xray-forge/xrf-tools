/// Time outside an envelope's keys wrapped back into their span, `range` (`xrCore/Animation/interp.cpp`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AnimationWrap {
  /// Wrapped time.
  pub time: f32,
  /// Number of spans between the given time and the wrapped one, negative before the keys.
  pub spans: i32,
}

impl AnimationWrap {
  /// Wraps `value` into `[low, high]`, giving `low` for a span of no length.
  pub(crate) fn new(value: f32, low: f32, high: f32) -> Self {
    let span: f32 = high - low;

    if span == 0.0 {
      return Self { time: low, spans: 0 };
    }

    let time: f32 = low + value - span * (value / span).floor();
    let rounding: f32 = if time > value { 0.5 } else { -0.5 };

    Self {
      time,
      spans: -(((time - value) / span + rounding) as i32),
    }
  }
}
