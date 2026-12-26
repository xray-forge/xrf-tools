use xrf_error::XrfResult;

use crate::source::XmlElementSpan;
use crate::source::xml_repair::XmlRepair;
use crate::xml_descendants::XmlDescendants;

/// Parsed document that owns the text its elements' ranges address.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XmlSourceDocument {
  source: String,
  root: XmlElementSpan,
}

impl XmlSourceDocument {
  /// Parses a document, keeping every element's position in the text.
  ///
  /// When a strict parse fails, a same-length repaired copy is parsed instead, since shipped files hold comment
  /// banners, bare ampersands and misplaced declarations that XML forbids and the engine accepts.
  ///
  /// A DTD is always refused: an element expanded from an entity has its range inside the entity's declaration, so an
  /// edit would replace the wrong bytes.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when neither the input nor its repaired copy is well-formed, for a DTD, or when elements
  /// nest deeper than [`XmlParseOptions::MAX_DEPTH`](crate::XmlParseOptions::MAX_DEPTH).
  pub fn parse(source: String) -> XrfResult<Self> {
    let root: XmlElementSpan = match XmlElementSpan::parse(&source, &source) {
      Ok(parsed) => parsed,
      // The repaired attempt's error is reported, since it names what is wrong beyond the tolerated constructs.
      Err(_) => XmlElementSpan::parse(&source, &XmlRepair::repair(&source))?,
    };

    Ok(Self { source, root })
  }

  /// Returns the text every range in this document addresses.
  pub fn get_source(&self) -> &str {
    &self.source
  }

  pub fn get_root(&self) -> &XmlElementSpan {
    &self.root
  }

  /// Iterates over the root and all descendants named exactly `name`, in document order.
  pub fn elements_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a XmlElementSpan> + 'a {
    XmlDescendants::including(&self.root).filter(move |element| element.get_name() == name)
  }

  /// Returns the source text, for an edit to change it in place.
  pub fn into_source(self) -> String {
    self.source
  }
}
