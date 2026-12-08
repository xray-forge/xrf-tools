use xrf_xml::XmlElementSpan;

/// Text values an info portion writes as child elements, trimmed, with empty text as no value.
pub(crate) struct DialogPartnerText;

impl DialogPartnerText {
  /// Every child of this name's value, in declaration order.
  pub(crate) fn all(element: &XmlElementSpan, name: &str) -> Vec<String> {
    element
      .children_named(name)
      .map(|child| child.get_text().trim().to_owned())
      .filter(|value| !value.is_empty())
      .collect()
  }
}
