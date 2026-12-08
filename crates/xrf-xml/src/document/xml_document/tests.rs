use xrf_text::XrayEncoding;

use crate::document::{XmlDocument, XmlElement};
use crate::xml_parse_options::XmlParseOptions;

#[test]
fn parses_elements_attributes_and_text() {
  let document: XmlDocument = XmlDocument::parse(
    "<root><entry id=\"first\">value</entry><group><entry id=\"second\"/></group></root>",
    XmlParseOptions::default(),
  )
  .unwrap();

  let entries: Vec<&XmlElement> = document.elements_named("entry").collect();

  assert_eq!(document.get_root().get_name(), "root");
  assert_eq!(entries.len(), 2);
  assert_eq!(entries[0].find_attribute("id"), Some("first"));
  assert_eq!(entries[0].get_text(), "value");
}

#[test]
fn parses_declared_windows_1251_encoding() {
  let source: &str = "<?xml version=\"1.0\" encoding=\"windows-1251\"?><root><text>Привет</text></root>";
  let encoded: Vec<u8> = XrayEncoding::WINDOWS_1251.encode(source).unwrap();

  let document: XmlDocument = XmlDocument::parse_bytes(&encoded, XmlParseOptions::default()).unwrap();

  assert_eq!(document.elements_named("text").next().unwrap().get_text(), "Привет");
}

/// Bytes the declared encoding cannot decode are a defect of the document, never an IO failure.
#[test]
fn reports_undecodable_bytes_as_an_encoding_error() {
  let error = XmlDocument::parse_bytes(b"<root>\xff\xfe</root>", XmlParseOptions::default()).unwrap_err();

  assert!(matches!(error, xrf_error::XrfError::Invalid { .. }), "{error:?}");
}

#[test]
fn rejects_dtd_unless_enabled() {
  let source: &str = "<!DOCTYPE root [<!ELEMENT root EMPTY>]><root/>";

  assert!(XmlDocument::parse(source, XmlParseOptions::default()).is_err());
  assert!(XmlDocument::parse(source, XmlParseOptions { allow_dtd: true }).is_ok());
}

#[test]
fn refuses_nesting_past_the_depth_bound_rather_than_overflowing() {
  let nested = |depth: usize| format!("{}x{}", "<a>".repeat(depth), "</a>".repeat(depth));
  let deepest: String = nested(XmlParseOptions::MAX_DEPTH);

  // The deepest document accepted is parsed, cloned, compared, formatted and dropped on a main thread's stack, since
  // each of those recurses once per level.
  std::thread::Builder::new()
    .stack_size(1 << 20)
    .spawn(move || {
      let document: XmlDocument = XmlDocument::parse(&deepest, XmlParseOptions::default()).unwrap();

      assert_eq!(document.clone(), document);
      assert!(format!("{document:?}").len() > XmlParseOptions::MAX_DEPTH);
    })
    .unwrap()
    .join()
    .unwrap();

  let error: String = XmlDocument::parse(&nested(XmlParseOptions::MAX_DEPTH + 1), XmlParseOptions::default())
    .unwrap_err()
    .to_string();

  assert!(
    error.contains(&format!("deeper than {} levels", XmlParseOptions::MAX_DEPTH)),
    "{error}"
  );
  assert!(XmlDocument::parse(&nested(100_000), XmlParseOptions::default()).is_err());
}

#[test]
fn finds_nested_elements_at_any_depth() {
  let document: XmlDocument = XmlDocument::parse(
    "<root><a><b><target id=\"deep\"/></b></a></root>",
    XmlParseOptions::default(),
  )
  .unwrap();

  assert_eq!(
    document.elements_named("target").next().unwrap().find_attribute("id"),
    Some("deep")
  );
}

#[test]
fn keeps_attributes_in_document_order() {
  let document: XmlDocument =
    XmlDocument::parse("<root a=\"1\" b=\"2\" c=\"3\"/>", XmlParseOptions::default()).unwrap();

  assert_eq!(
    document.get_root().get_attributes().collect::<Vec<_>>(),
    vec![("a", "1"), ("b", "2"), ("c", "3")]
  );
}

#[test]
fn separates_direct_children_from_all_descendants() {
  let document: XmlDocument = XmlDocument::parse(
    "<root><item id=\"1\"/><group><item id=\"2\"/></group></root>",
    XmlParseOptions::default(),
  )
  .unwrap();

  assert_eq!(document.get_root().children_named("item").count(), 1);
  assert_eq!(document.get_root().descendants_named("item").count(), 2);
}
