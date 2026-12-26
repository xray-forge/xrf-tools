# xrf-xml

XML reading, source ranges, encoding detection, include expansion and escaping for X-Ray tools.

This crate owns XML mechanics only. Translation languages, dialog and texture schemas, file access and staged writes
belong to the crates that use it. Parser dependencies stay internal.

## Choose a document

| Type                | Holds                                            | Use when                                                                               |
| ------------------- | ------------------------------------------------ | -------------------------------------------------------------------------------------- |
| `XmlDocument`       | A tree of `XmlElement`s, detached from the input | Reading elements, attributes and text (texture descriptions)                           |
| `XmlSourceDocument` | Decoded source text plus `XmlElementSpan` ranges | An editor needs the original spelling, comments and whitespace (translations, dialogs) |

Both:

- expose case-sensitive local names and attributes in source order, without namespaces;
- return from `get_text()` the direct text children concatenated, CDATA and resolved entities included, but no text
  inside child elements;
- walk the root and its descendants with `elements_named`, in document order; an element's `children_named` visits
  direct children, and `descendants` and `descendants_named` leave out the element itself;
- refuse elements nested deeper than `XmlParseOptions::MAX_DEPTH` (32; shipped game data nests eight at most), which
  could otherwise overflow the stack;
- hold too little to write an existing document back.

## Read XML

```rust
use xrf_xml::{XmlDocument, XmlParseOptions};

fn main() -> xrf_error::XrfResult {
  let document: XmlDocument = XmlDocument::parse(
    "<root><sound>weapons\\shot</sound><group><sound>ambient\\wind</sound></group></root>",
    XmlParseOptions::default(),
  )?;

  let references: Vec<&str> = document.elements_named("sound").map(|element| element.get_text()).collect();

  assert_eq!(references, ["weapons\\shot", "ambient\\wind"]);

  Ok(())
}
```

DTDs are refused unless `XmlParseOptions::allow_dtd` is set; elements their entities expand count towards the nesting
limit.

`XmlDocument::parse_bytes` decodes by the document's declaration, defaulting to UTF-8:

- `XmlEncoding::find_declared` accepts a declaration only after an optional UTF-8 byte order mark, blank space and the
  comment banners shipped mods put above it.
- Labels are UTF-8 and Windows-1250, 1251 and 1252, including the `cp1250`, `cp1251` and `cp1252` aliases.
  `XmlEncoding::from_label` resolves one.
- A byte order mark is stripped. Neither it nor the encoding is kept for writing, so an editor records them itself.

## Retain source ranges

```rust
use xrf_xml::{XmlEscape, XmlSourceDocument};

fn main() -> xrf_error::XrfResult {
  let document: XmlSourceDocument =
    XmlSourceDocument::parse("<root><!-- keep this --><text>old &amp; new</text></root>".to_owned())?;

  let text = document.get_root().find_child("text").expect("text element");
  assert_eq!(text.get_text(), "old & new");

  let range = text.get_content_range().expect("paired tags").clone();
  assert_eq!(&document.get_source()[range.clone()], "old &amp; new");

  let mut edited: String = document.into_source();
  edited.replace_range(range, &XmlEscape::text("replacement & text"));
  assert_eq!(edited, "<root><!-- keep this --><text>replacement &amp; text</text></root>");

  Ok(())
}
```

Ranges are byte offsets into the owned UTF-8 string, not into a legacy-encoded file.

- `get_element_range()` includes both tags.
- `get_content_range()` covers everything between them, comments and child markup included. It is empty for an empty
  paired element, and `None` for a self-closing one.
- Apply several edits from the highest offset down, then validate the result before encoding and publishing it.

`XmlSourceDocument::parse` takes text already decoded, by `XmlEncoding::find_declared` and the fallback the format needs.

- It tries a strict parse, then a same-length copy that neutralizes comment banners (`--` inside a comment), bare
  ampersands, and an XML declaration that does not open the document, all of which shipped mods write.
- Ranges, `get_source()` and `into_source()` always refer to the original text, and a value the repair changed is read
  from it: a bare `&` reads as written, and CDATA keeps its dashes.
- It always refuses a DTD, since an element expanded from an entity would have its range inside the declaration.

## Expand includes

The engine splices `#include "<name>"` lines into a document before parsing it; shipped character descriptions get most
of their content that way. `XmlIncludes::expand` does the same over bytes, calling a reader for each name.

```rust
use xrf_text::XrayEncoding;
use xrf_xml::XmlIncludes;

fn main() -> xrf_error::XrfResult {
  let source: &[u8] = b"<root>\n#include \"part.xml\"\n</root>";
  let expanded: Vec<u8> = XmlIncludes::expand(source, XrayEncoding::UTF_8, &mut |name| {
    assert_eq!(name, "part.xml");

    Ok(b"<part/>\n".to_vec())
  })?;

  assert_eq!(expanded, b"<root>\n<part/>\n</root>");

  Ok(())
}
```

- The encoding is the one the caller reads the document in. It decodes the names of nested includes too, since included
  files lose their byte order mark and declaration.
- An included file not ending in a newline is followed by CRLF, as in the engine.
- As in the engine's loaders, these are errors: an unquoted name or one outside 1 to 1024 bytes, a name the encoding
  cannot decode, a missing include, and nesting past 128 levels.
- `XmlIncludes::list` returns a document's include names without reading them, skipping malformed directives.

## Read a game tree's XML

`XmlEngineSource` reads a document as the engine's loader does:

- `parse` expands includes through a reader keyed by logical path, then decodes the result and parses it with
  `XmlSourceDocument::parse`. `resolve_include` gives the path: the engine opens names under `$game_config$`, so
  `gameplay\x.xml` is `configs\gameplay\x.xml`.
- `find_encoding` and `decode` take a UTF-8 byte order mark first, then the declaration, then Windows-1251, the engine's
  assumption for gameplay configs; UTF-16 is refused. `split_byte_order_mark` keeps a mark for a rewrite.
- `list_included` returns every file that a tree's documents include. Do not read those on their own: the engine never
  loads a part alone, and many have no root.

## Write XML

A crate writing XML builds the text itself and escapes each raw value it splices in; an existing entity is escaped
again.

- `XmlEscape::text` escapes `&`, `<`, and the `>` of a `]]>`. Every other `>`, quote and apostrophe stays raw, as in
  shipped data.
- `XmlEscape::attribute` also escapes `"`, and writes tabs and line breaks as character references, which a parser would
  otherwise read back as spaces.
- Neither checks that the characters are valid in XML.

## Errors

Every failure is `XrfError::Invalid`: malformed XML, nesting past the limit, a refused DTD, an unsupported encoding
label, or bytes that do not decode.

## Checks

Run `cargo test --locked -p xrf-xml` from the repository root.
