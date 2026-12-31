use std::borrow::Cow;
use std::ops::Range;

use xrf_error::XrfResult;

use crate::source::xml_unescape::XmlUnescape;
use crate::xml_branch::XmlBranch;
use crate::xml_descendants::XmlDescendants;
use crate::xml_parse_options::XmlParseOptions;

/// XML element with its position in the text it was parsed from.
///
/// Ranges are byte offsets into that text, so a document can be edited in place: everything outside a replaced range
/// keeps its bytes, comments and indentation included.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlElementSpan {
  name: String,
  attributes: Vec<(String, String)>,
  element: Range<usize>,
  content: Option<Range<usize>>,
  text: String,
  children: Vec<Self>,
}

impl XmlElementSpan {
  /// Parses `parsable`, a same-length copy of `input`, and returns its root with ranges and values addressing `input`.
  pub(crate) fn parse(input: &str, parsable: &str) -> XrfResult<Self> {
    let document: roxmltree::Document<'_> = XmlParseOptions::default().parse(parsable)?;

    Ok(Self::from_node(input, parsable, document.root_element()))
  }

  /// Builds an element from a node of `parsable`, with ranges and values addressing `input`.
  fn from_node(input: &str, parsable: &str, node: roxmltree::Node<'_, '_>) -> Self {
    let element: Range<usize> = node.range();
    let mut children: Vec<Self> = Vec::new();

    // A plain loop keeps one stack frame per level; an unoptimized `collect` adds iterator frames.
    for child in node.children().filter(roxmltree::Node::is_element) {
      children.push(Self::from_node(input, parsable, child));
    }

    Self {
      name: node.tag_name().name().to_owned(),
      attributes: node
        .attributes()
        .map(|attribute| {
          let value: String = match Self::find_changed_source(input, parsable, attribute.range_value()) {
            Some(raw) => XmlUnescape::attribute(raw),
            None => attribute.value().to_owned(),
          };

          (attribute.name().to_owned(), value)
        })
        .collect(),
      children,
      text: node
        .children()
        .filter(roxmltree::Node::is_text)
        .map(
          |child| match Self::find_changed_source(input, parsable, child.range()) {
            Some(raw) => Cow::Owned(XmlUnescape::text(raw)),
            None => Cow::Borrowed(child.text().unwrap_or_default()),
          },
        )
        .collect(),
      content: Self::find_content(input, &element),
      element,
    }
  }

  pub fn get_name(&self) -> &str {
    &self.name
  }

  pub fn find_attribute(&self, name: &str) -> Option<&str> {
    self
      .attributes
      .iter()
      .find(|(attribute, _)| attribute == name)
      .map(|(_, value)| value.as_str())
  }

  /// Iterates over `(name, value)` pairs in source order, for a validator that looks for unexpected attributes.
  pub fn get_attributes(&self) -> impl Iterator<Item = (&str, &str)> {
    self
      .attributes
      .iter()
      .map(|(name, value)| (name.as_str(), value.as_str()))
  }

  /// Returns the byte range of the whole element, both tags included.
  pub fn get_element_range(&self) -> &Range<usize> {
    &self.element
  }

  /// Returns the byte range between the tags, or `None` for a self-closing element, which must be rewritten whole.
  pub fn get_content_range(&self) -> Option<&Range<usize>> {
    self.content.as_ref()
  }

  /// Returns the text content with entities resolved, unlike the raw text of the content range.
  pub fn get_text(&self) -> &str {
    &self.text
  }

  pub fn get_children(&self) -> impl Iterator<Item = &Self> {
    self.children.iter()
  }

  pub fn find_child<'a>(&'a self, name: &'a str) -> Option<&'a Self> {
    self.children.iter().find(move |child| child.name == name)
  }

  pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Self> + 'a {
    self.children.iter().filter(move |child| child.name == name)
  }

  /// Iterates over descendants in document order, excluding this element.
  pub fn descendants(&self) -> impl Iterator<Item = &Self> {
    XmlDescendants::excluding(self)
  }

  /// Iterates over descendants with the exact tag name in document order, excluding this element.
  pub fn descendants_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Self> + 'a {
    self.descendants().filter(move |element| element.name == name)
  }

  /// Returns the source of a node whose bytes the repair changed, which the parser's values would misread.
  ///
  /// Returns `None` for a node the repair left alone, and for every node of a document that parsed as written: those
  /// keep the parser's values.
  fn find_changed_source<'a>(input: &'a str, parsable: &str, range: Range<usize>) -> Option<&'a str> {
    // A document that parsed as written is its own parsable copy.
    if std::ptr::eq(input, parsable) {
      return None;
    }

    let raw: &'a str = input.get(range.clone())?;

    (parsable.get(range) != Some(raw)).then_some(raw)
  }

  /// Returns the byte range between an element's tags.
  ///
  /// Found from the element's own range, since an element may have no text child, or several once entity references
  /// split it. The closing tag is the element's last `</`: nothing after it can hold one, even with a prefixed name or
  /// blanks before the `>`.
  fn find_content(input: &str, element: &Range<usize>) -> Option<Range<usize>> {
    let source: &str = input.get(element.clone())?;

    // Only a self-closing element ends this way, since a closing tag ends with its name or blanks before the `>`.
    if source.ends_with("/>") {
      return None;
    }

    let content_start: usize = Self::find_start_tag_end(source)?;
    let content_end: usize = source.rfind("</")?;

    (content_start <= content_end).then(|| element.start + content_start..element.start + content_end)
  }

  /// Returns the offset just past a start tag's `>`, skipping any `>` inside a quoted attribute value.
  fn find_start_tag_end(source: &str) -> Option<usize> {
    let mut quote: Option<u8> = None;

    for (index, byte) in source.bytes().enumerate() {
      match quote {
        Some(open) if byte == open => quote = None,
        Some(_) => {}
        None if byte == b'"' || byte == b'\'' => quote = Some(byte),
        None if byte == b'>' => return Some(index + 1),
        None => {}
      }
    }

    None
  }
}

impl XmlBranch for XmlElementSpan {
  fn get_child_elements(&self) -> &[Self] {
    &self.children
  }
}

#[cfg(test)]
mod tests;
