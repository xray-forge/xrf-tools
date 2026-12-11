use xrf_error::{XrfError, XrfResult};

/// Parsing behavior shared by X-Ray XML readers.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct XmlParseOptions {
  /// Whether a document declaring a DTD is accepted. Off by default, because a DTD is an input the
  /// engine never writes and a parser feature worth not exposing to untrusted game data.
  pub allow_dtd: bool,
}

impl XmlParseOptions {
  /// How deep elements may nest, the root counting as one.
  ///
  /// Both trees are built, compared, cloned and dropped by recursion, once per level, so an unbounded depth would let a
  /// few kilobytes of nested tags overflow the stack and abort the process rather than fail the parse. Shipped game
  /// data nests eight levels at most; the bound leaves four times that.
  pub const MAX_DEPTH: usize = 32;

  /// Parse `input` under these options, refusing a document nested deeper than [`Self::MAX_DEPTH`].
  ///
  /// # Errors
  ///
  /// Returns an invalid error for malformed XML, a DTD these options refuse, or nesting past the bound.
  pub(crate) fn parse(self, input: &str) -> XrfResult<roxmltree::Document<'_>> {
    let document: roxmltree::Document<'_> = roxmltree::Document::parse_with_options(
      input,
      roxmltree::ParsingOptions {
        allow_dtd: self.allow_dtd,
        ..roxmltree::ParsingOptions::default()
      },
    )
    .map_err(|error| XrfError::invalid(format!("Failed to parse XML: {error}")))?;

    Self::ensure_depth(&document)?;

    Ok(document)
  }

  /// Fails when the parsed document's elements nest deeper than [`Self::MAX_DEPTH`].
  ///
  /// Measured on the parser's own tree, which it builds and walks without recursing, before any recursive tree is built
  /// from it. Every element counts, those a DTD's entities expand included.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the line where nesting first passes the bound.
  fn ensure_depth(document: &roxmltree::Document<'_>) -> XrfResult {
    // The elements enclosing the one visited, outermost first. Elements come in document order, so whichever of them is
    // not the visited one's parent has closed before it.
    let mut open: Vec<roxmltree::NodeId> = Vec::with_capacity(Self::MAX_DEPTH);

    for element in document.descendants().filter(roxmltree::Node::is_element) {
      let parent: Option<roxmltree::NodeId> = element.parent().map(|parent| parent.id());

      while open.last().is_some_and(|last| Some(*last) != parent) {
        open.pop();
      }

      open.push(element.id());

      if open.len() > Self::MAX_DEPTH {
        return Err(XrfError::invalid(format!(
          "Failed to parse XML: elements nest deeper than {} levels at line {}",
          Self::MAX_DEPTH,
          document.text_pos_at(element.range().start).row
        )));
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use crate::xml_parse_options::XmlParseOptions;

  #[test]
  fn refuses_nesting_past_the_bound_naming_its_line() {
    let source: String = format!(
      "<a>\n{}{}",
      "<b>\n".repeat(XmlParseOptions::MAX_DEPTH),
      "</b>".repeat(XmlParseOptions::MAX_DEPTH)
    ) + "</a>";
    let error: String = XmlParseOptions::default().parse(&source).unwrap_err().to_string();

    assert!(
      error.contains(&format!(
        "deeper than {} levels at line {}",
        XmlParseOptions::MAX_DEPTH,
        XmlParseOptions::MAX_DEPTH + 1
      )),
      "{error}"
    );
  }

  #[test]
  fn counts_no_markup_inside_comments_cdata_instructions_or_attribute_values() {
    let deep: String = "<b>".repeat(XmlParseOptions::MAX_DEPTH + 1);

    for source in [
      format!("<a><!-- {deep} --></a>"),
      format!("<a><![CDATA[{deep}]]></a>"),
      format!("<a><?pi {deep}?></a>"),
      format!("<a note=\"{}\"/>", deep.replace('<', "&lt;")),
    ] {
      assert!(XmlParseOptions::default().parse(&source).is_ok(), "for {source}");
    }
  }

  #[test]
  fn counts_the_elements_a_dtd_entity_expands() {
    let depth: usize = XmlParseOptions::MAX_DEPTH;
    let source: String = format!(
      "<!DOCTYPE a [<!ENTITY e '{}{}'>]><a>&e;</a>",
      "<b>".repeat(depth),
      "</b>".repeat(depth)
    );

    assert!(XmlParseOptions { allow_dtd: true }.parse(&source).is_err());
  }

  #[test]
  fn refuses_unclosed_elements_as_malformed_rather_than_deep() {
    let error: String = XmlParseOptions::default()
      .parse(&"<a>".repeat(100_000))
      .unwrap_err()
      .to_string();

    assert!(!error.contains("deeper than"), "{error}");
  }
}
