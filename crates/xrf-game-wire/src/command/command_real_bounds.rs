/// The bounds of a real number or a point's axes and the precision its type holds them in: each end taken itself
/// (`min = ..`) or only past it (`above = ..`), and whether its values are `f32`s, read and written as `f32` so a
/// value narrows before it is bounded and writes as its type's own shortest form.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommandRealBounds {
  pub min: f64,
  pub max: f64,
  /// Whether `min` itself is refused, a value only above it taken.
  pub is_min_open: bool,
  /// Whether `max` itself is refused, a value only below it taken.
  pub is_max_open: bool,
  /// Whether its values are `f32`s rather than `f64`s.
  pub is_single: bool,
}

impl CommandRealBounds {
  /// From `min` to `max`, both taken, as `f64`s.
  pub fn new(min: f64, max: f64) -> Self {
    Self {
      min,
      max,
      is_min_open: false,
      is_max_open: false,
      is_single: false,
    }
  }

  /// Whether `value` is within them.
  pub fn contains(&self, value: f64) -> bool {
    let is_above: bool = if self.is_min_open {
      value > self.min
    } else {
      value >= self.min
    };
    let is_below: bool = if self.is_max_open {
      value < self.max
    } else {
      value <= self.max
    };

    is_above && is_below
  }

  /// `value` as its type holds it: narrowed to the nearest `f32` where its values are `f32`s, which may be infinite.
  pub fn hold(&self, value: f64) -> f64 {
    if self.is_single { f64::from(value as f32) } else { value }
  }

  /// `word` read as a number its type holds, an `f32` read as one rather than narrowed from an `f64`; none for a word
  /// that is no number.
  pub(crate) fn read_word(&self, word: &str) -> Option<f64> {
    if self.is_single {
      word.parse::<f32>().ok().map(f64::from)
    } else {
      word.parse::<f64>().ok()
    }
  }

  /// `value`, one it holds, as a line writes it: its type's shortest form that reads back as the same value.
  pub(crate) fn format_word(&self, value: f64) -> String {
    if self.is_single {
      (value as f32).to_string()
    } else {
      value.to_string()
    }
  }

  /// `value` as a refusal names it: as a line writes it, in exponent form where it is far from 1
  /// (`3.4028235e38`).
  pub(crate) fn format_number(&self, value: f64) -> String {
    let is_far: bool = value.is_finite() && value != 0.0 && !(1e-4..1e16).contains(&value.abs());

    match (self.is_single, is_far) {
      (true, true) => format!("{:e}", value as f32),
      (false, true) => format!("{value:e}"),
      _ => self.format_word(value),
    }
  }

  /// The lower end as a refusal names it: `above 0` where open, else `0`.
  pub(crate) fn format_min(&self) -> String {
    if self.is_min_open {
      format!("above {}", self.format_number(self.min))
    } else {
      self.format_number(self.min)
    }
  }

  /// The upper end as a refusal names it: `below 10` where open, else `10`.
  pub(crate) fn format_max(&self) -> String {
    if self.is_max_open {
      format!("below {}", self.format_number(self.max))
    } else {
      self.format_number(self.max)
    }
  }
}
