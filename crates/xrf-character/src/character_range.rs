use xrf_xml::XmlElementSpan;

/// A rank or reputation as a character or profile states it: one value, or a range one is drawn from.
///
/// One value reads as a range whose ends are equal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CharacterRange {
  /// The lowest value, never above `max`.
  pub min: i32,
  /// The highest value, never below `min`.
  pub max: i32,
}

impl CharacterRange {
  const MIN_ATTRIBUTE: &'static str = "min";
  const MAX_ATTRIBUTE: &'static str = "max";

  /// Read the first child of this name the way `CSpecificCharacter::load_shared` and `CCharacterInfo::load_shared` do:
  /// its `min` and `max` attributes when it has both, ordered, or else its text as one value. `None` for an element
  /// that is absent or states neither.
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

  /// Whether the range holds one value only, which the engine takes as is rather than drawing.
  pub fn is_single(&self) -> bool {
    self.min == self.max
  }
}
