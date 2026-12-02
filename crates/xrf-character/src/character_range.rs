use xrf_xml::XmlElementSpan;

/// Rank or reputation as a value or a range to draw from; a single value is a range with equal ends.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CharacterRange {
  /// Lowest value, never above `max`.
  pub min: i32,
  /// Highest value, never below `min`.
  pub max: i32,
}

impl CharacterRange {
  const MIN_ATTRIBUTE: &'static str = "min";
  const MAX_ATTRIBUTE: &'static str = "max";

  /// Reads the first child `name` as the engine does: ordered `min` and `max` attributes when both exist, else its text
  /// as one value. `None` when absent or empty.
  pub(crate) fn read(element: &XmlElementSpan, name: &str) -> Option<Self> {
    let child: &XmlElementSpan = element.child_named(name)?;
    let min: Option<i32> = child.attribute(Self::MIN_ATTRIBUTE).map(xrf_utils::read_engine_integer);
    let max: Option<i32> = child.attribute(Self::MAX_ATTRIBUTE).map(xrf_utils::read_engine_integer);

    if let (Some(min), Some(max)) = (min, max) {
      return Some(Self {
        min: min.min(max),
        max: min.max(max),
      });
    }

    let text: &str = child.text().trim();

    (!text.is_empty()).then(|| {
      let value: i32 = xrf_utils::read_engine_integer(text);

      Self { min: value, max: value }
    })
  }

  /// Returns whether the range is a single value, which the engine uses without drawing.
  pub fn is_single(&self) -> bool {
    self.min == self.max
  }
}
