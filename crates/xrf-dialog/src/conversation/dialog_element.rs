use std::ops::Range;

use xrf_xml::XmlElementSpan;

use crate::conversation::dialog_element_kind::DialogElementKind;

/// Child element of a dialog or a phrase, as written.
///
/// Elements are kept as an ordered list because most kinds repeat, and the order of `next` elements is the order the
/// player sees the options in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DialogElement {
  name: String,
  value: String,
  range: Range<usize>,
}

impl DialogElement {
  pub fn new(name: String, value: String, range: Range<usize>) -> Self {
    Self { name, value, range }
  }

  /// Returns the element name as written.
  pub fn get_name(&self) -> &str {
    &self.name
  }

  /// Returns the text content with entity references resolved.
  pub fn get_value(&self) -> &str {
    &self.value
  }

  /// Returns the byte range of the whole element in the document source.
  pub fn get_range(&self) -> &Range<usize> {
    &self.range
  }

  pub fn get_kind(&self) -> DialogElementKind {
    DialogElementKind::from_name(&self.name)
  }

  /// Returns whether a flag element is set: the engine takes any content as true, and shipped data writes `1`.
  pub fn is_enabled(&self) -> bool {
    !self.value.trim().is_empty() && self.value.trim() != "0"
  }
}

/// Copies the element's name, text and range.
impl From<&XmlElementSpan> for DialogElement {
  fn from(element: &XmlElementSpan) -> Self {
    Self::new(
      element.get_name().to_owned(),
      element.get_text().to_owned(),
      element.get_element_range().clone(),
    )
  }
}
