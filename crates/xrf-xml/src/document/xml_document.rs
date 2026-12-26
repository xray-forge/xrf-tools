use xrf_error::XrfResult;

use crate::decode::XmlEncoding;
use crate::document::XmlElement;
use crate::xml_descendants::XmlDescendants;
use crate::xml_parse_options::XmlParseOptions;

/// Parsed XML document detached from its input buffer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlDocument {
  root: XmlElement,
}

impl XmlDocument {
  /// Parses a UTF-8 XML string.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the input is not well-formed or nests elements deeper than
  /// [`XmlParseOptions::MAX_DEPTH`].
  pub fn parse(input: &str, options: XmlParseOptions) -> XrfResult<Self> {
    Ok(Self {
      root: XmlElement::from_node(options.parse(input)?.root_element()),
    })
  }

  /// Decodes XML bytes by their declaration, or as UTF-8 without one, and parses them.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an unsupported encoding, bytes that do not decode, or what [`Self::parse`] refuses.
  pub fn parse_bytes(input: &[u8], options: XmlParseOptions) -> XrfResult<Self> {
    Self::parse(&XmlEncoding::decode(input)?, options)
  }

  /// Returns the document element.
  pub fn get_root(&self) -> &XmlElement {
    &self.root
  }

  /// Iterates over the root and all descendants named exactly `name`, in document order.
  pub fn elements_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a XmlElement> + 'a {
    XmlDescendants::including(&self.root).filter(move |element| element.get_name() == name)
  }
}

#[cfg(test)]
mod tests;
