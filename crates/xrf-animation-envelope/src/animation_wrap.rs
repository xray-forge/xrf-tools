/// A time outside an envelope's keys brought back into their span, `range` (`xrCore/Animation/interp.cpp`), for the
/// behaviours that play the keyed span over again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AnimationWrap {
  /// The time inside `[low, high]`.
  pub time: f32,
  /// How many spans the time was moved forward by, negative where it was moved back.
  pub spans: i32,
}

impl AnimationWrap {
  /// `range`: `value` brought into `[low, high]`, which is `low` for a span of no length.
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
