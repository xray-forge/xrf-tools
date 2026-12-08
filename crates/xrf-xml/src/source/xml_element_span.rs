use std::borrow::Cow;
use std::ops::Range;

use xrf_error::XrfResult;

use crate::source::xml_unescape::XmlUnescape;
use crate::xml_descendants::{XmlBranch, XmlDescendants};
use crate::xml_parse_options::XmlParseOptions;

/// An element together with where it sits in the text it was parsed from.
///
/// Ranges are byte offsets into that text, which is what makes editing a document in place possible:
/// everything outside a spliced range keeps the bytes it was read with, including the comments and
/// indentation that re-serializing would drop.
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
  /// The root of `parsable`, a same-length copy of `input`, its ranges and values addressing `input`.
  pub(crate) fn parse(input: &str, parsable: &str) -> XrfResult<Self> {
    let document: roxmltree::Document<'_> = XmlParseOptions::default().parse(parsable)?;

    Ok(Self::from_node(input, parsable, document.root_element()))
  }

  /// One element of the parse of `parsable`, its ranges and values addressing `input`.
  fn from_node(input: &str, parsable: &str, node: roxmltree::Node<'_, '_>) -> Self {
    let element: Range<usize> = node.range();
    let mut children: Vec<Self> = Vec::new();

    // Recursing from a plain loop keeps each level's stack to this one frame, rather than the iterator frames `collect`
    // stacks between levels in an unoptimized build.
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

  /// Iterates over `(name, value)` pairs in source order.
  ///
  /// Asking by name answers what a reader wants; enumerating answers what a validator wants, which is
  /// whether the element carries an attribute nobody expected.
  pub fn get_attributes(&self) -> impl Iterator<Item = (&str, &str)> {
    self
      .attributes
      .iter()
      .map(|(name, value)| (name.as_str(), value.as_str()))
  }

  /// Byte range of the whole element, both tags included.
  pub fn get_element_range(&self) -> &Range<usize> {
    &self.element
  }

  /// Byte range of everything between the tags. `None` for a self-closing element, which has no
  /// content to replace and has to be rewritten whole instead.
  pub fn get_content_range(&self) -> Option<&Range<usize>> {
    self.content.as_ref()
  }

  /// Text content with entities resolved, which is not what the content range holds.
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

  /// Iterates over descendants with the exact tag name, excluding this element.
  pub fn descendants_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Self> + 'a {
    self.descendants().filter(move |element| element.name == name)
  }

  /// The source of a node whose bytes the repair changed, which the parser's own values would misread.
  ///
  /// `None` for every node of a document that parsed as written, and for every node of a repaired one the repair left
  /// alone, so those keep exactly the values the parser resolved.
  fn find_changed_source<'a>(input: &'a str, parsable: &str, range: Range<usize>) -> Option<&'a str> {
    // A document that parsed as written is its own parsable copy, so nothing in it changed.
    if std::ptr::eq(input, parsable) {
      return None;
    }

    let raw: &'a str = input.get(range.clone())?;

    (parsable.get(range) != Some(raw)).then_some(raw)
  }

  /// Locate the span between an element's tags without trusting its text children.
  ///
  /// Derived from the element's own range rather than from a text node, because an element may hold no
  /// text child at all, or several once entity references split it. Both cases still have exactly one
  /// stretch of source between the tags, and that stretch is what an edit replaces. The closing tag is the element's
  /// last `</`, since nothing after it can hold one, which holds for a prefixed name and blanks before its `>` alike.
  fn find_content(input: &str, element: &Range<usize>) -> Option<Range<usize>> {
    let source: &str = input.get(element.clone())?;

    // Only a self-closing element ends this way: a closing tag ends with its name or blanks before the `>`.
    if source.ends_with("/>") {
      return None;
    }

    let content_start: usize = Self::find_start_tag_end(source)?;
    let content_end: usize = source.rfind("</")?;

    (content_start <= content_end).then(|| element.start + content_start..element.start + content_end)
  }

  /// The offset just past a start tag's `>`, skipping any `>` inside a quoted attribute value.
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
