use xrf_xml::XmlElementSpan;

/// Text values a character or profile writes as child elements, trimmed, with empty text as no value.
pub(crate) struct CharacterText;

impl CharacterText {
  /// Returns the first child `name`'s value, the one the engine reads for single-valued fields.
  pub(crate) fn first(element: &XmlElementSpan, name: &str) -> Option<String> {
    element
      .find_child(name)
      .map(|child| child.get_text().trim().to_owned())
      .filter(|value| !value.is_empty())
  }

  /// Returns every child `name`'s value in declaration order.
  pub(crate) fn all(element: &XmlElementSpan, name: &str) -> Vec<String> {
    element
      .children_named(name)
      .map(|child| child.get_text().trim().to_owned())
      .filter(|value| !value.is_empty())
      .collect()
  }
}
