use xrf_xml::XmlElementSpan;

/// Reader of the text values an info portion writes as child elements.
pub(crate) struct DialogPartnerText;

impl DialogPartnerText {
  /// Returns the trimmed text of every child named `name`, in declaration order, without empty ones.
  pub(crate) fn all(element: &XmlElementSpan, name: &str) -> Vec<String> {
    element
      .children_named(name)
      .map(|child| child.get_text().trim().to_owned())
      .filter(|value| !value.is_empty())
      .collect()
  }
}
