use xrf_xml::XmlElementSpan;

/// The text values an info portion writes as child elements.
///
/// Trimmed, and an empty one is no value at all, as `xrf-character` treats the text of characters and profiles.
pub(crate) struct DialogPartnerText;

impl DialogPartnerText {
  /// Every child of this name's value, in declaration order.
  pub(crate) fn all(element: &XmlElementSpan, name: &str) -> Vec<String> {
    element
      .children_named(name)
      .map(|child| child.text().trim().to_owned())
      .filter(|value| !value.is_empty())
      .collect()
  }
}
