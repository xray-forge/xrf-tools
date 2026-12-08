# xrf-xml

Shared XML reading, source ranges, encoding detection, include expansion and output for X-Ray tools.

This crate owns XML mechanics only. Translation languages, dialog schemas, texture descriptions, file access and staged
writes belong to the crates that use it. The public API is exported from `xrf_xml`; parser dependencies stay internal.

## Choose a document

| Type                | Holds                                            | Use when                                                                               |
| ------------------- | ------------------------------------------------ | -------------------------------------------------------------------------------------- |
| `XmlDocument`       | A tree of `XmlElement`s, detached from the input | Reading elements, attributes and text (texture descriptions)                           |
| `XmlSourceDocument` | Decoded source text plus `XmlElementSpan` ranges | An editor needs the original spelling, comments and whitespace (translations, dialogs) |

Both:

- expose case-sensitive local names and attributes in source order; namespace identities are discarded;
- return from `get_text()` the direct text children concatenated, including CDATA and resolved entities, but not text inside
  child elements;
- are not complete enough to re-serialize an existing document;
- refuse elements nested deeper than `XmlParseOptions::MAX_DEPTH` (32; shipped game data nests eight at most).

The depth is measured on the parser's own tree, which it builds without recursing, before either tree is built: both
trees recurse once per level, so a deeper document would otherwise overflow the stack and abort the process instead of
failing to parse.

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

Navigation:

- `elements_named` includes the root and walks descendants in document order.
- On an element of either tree, `children_named` visits direct children; `descendants` and `descendants_named` exclude
  the element itself.

DTDs are disabled by default; `XmlParseOptions::allow_dtd` enables them. The nesting limit counts the elements a DTD's
entities expand as well.

### Encodings

`XmlDocument::parse_bytes` decodes by the document's declaration, defaulting to UTF-8.

- `XmlEncoding::find_declared` looks for the declaration only where one may stand: after an optional UTF-8 byte order
  mark, blank space, and the comment banners shipped mods put above it. A declaration quoted in a comment, or named by
  another processing instruction, never counts.
- Supported labels: UTF-8 and Windows-1250, 1251 and 1252, including the `cp1250`, `cp1251` and `cp1252` aliases.
  `XmlEncoding::from_label` resolves a label already in hand.
- The decoder handles and strips a BOM. This API does not keep the original encoding or BOM for writing; the
  translation reader supplies its own fallback and keeps that metadata for edits; the dialog reader takes
  `XmlEngineSource`'s.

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
- `get_content_range()` includes everything between them, comments and child markup included. An empty paired element has
  an empty content range; a self-closing element has none.
- The start tag's end skips a `>` inside a quoted attribute value, and a closing tag may carry a prefix or blanks before
  its `>`.
- Replacing content removes everything in the range. Apply several edits from the highest offset down, then validate
  the result before encoding and publishing it.

### Parsing tolerantly

`XmlSourceDocument::parse` takes text already decoded: decode the file's bytes first, with
`XmlEncoding::find_declared` and the fallback your format needs.

- It always refuses a DTD, since an element expanded from an entity would have its range inside the declaration.
- It tries strict parsing first. If that fails, it retries on a same-length copy that neutralizes comment banners (`--`
  inside a comment), bare ampersands, and an XML declaration that does not open the document, all of which shipped mods
  write.
- No byte moves, so ranges stay valid, and `get_source()` and `into_source()` always return the original text.
- A value whose source the repair changed is read again from the original, so a bare `&` reads as written and CDATA
  keeps its dashes. Every other value is the parser's own.

## Expand includes

The engine splices `#include "<name>"` lines into a document before parsing it; shipped character descriptions get most
of their content that way. `XmlIncludes::expand` does the same over bytes, calling a reader for each name, in the
encoding the caller reads the document in: the engine opens a name by its bytes, so that encoding decodes the names and
the result alike.

- The engine opens names under `$game_config$`, so a game-tree reader maps `gameplay\x.xml` to
  `configs\gameplay\x.xml`.
- Included files lose their byte order mark and declaration, which decide nothing.
- `XmlIncludes::list` names a document's includes without reading them, to tell a file that only exists to be included
  from one that stands alone.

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

- A document with no `#include` is returned as written.
- An included file not ending in a newline is followed by CRLF, as the engine writes every copied line with a break.
- These are errors, as each is fatal to the engine's loaders: a malformed directive (an unquoted name, or one outside 1
  to 1024 bytes), a name the document's encoding cannot decode, a missing include, or nesting past 128 levels.
- `XmlIncludes::list` skips malformed directives instead.

## Read a game tree's XML

`XmlEngineSource` reads a document the way the engine's loader does, for a reader of a whole tree:

- `parse` expands includes through a reader keyed by logical path (`configs\<name>`, `resolve_include`), decodes the
  names and the result as `find_encoding` finds, and parses with `XmlSourceDocument::parse`'s repair, so comment banners and bare ampersands read as the engine reads them.
- `find_encoding` and `decode` take a UTF-8 byte order mark first, then the declaration, then windows-1251, the
  engine's assumption for gameplay configs; UTF-16 is refused. `split_byte_order_mark` keeps a mark for a rewrite.
- `list_included` names every file a tree's documents include. Leave those out and read them through the documents
  including them: the engine never loads a part alone, and many have no root.
- `XmlSourceDocument::elements_named` walks the root and its descendants as `XmlDocument::elements_named` does.

## Write XML

A crate writing XML builds the text itself and escapes each value it splices in:

- `XmlEscape::text` escapes `&`, `<`, and the `>` of a `]]>`. Every other `>`, quote and apostrophe stays raw, as
  shipped data writes them.
- `XmlEscape::attribute` also escapes `"` for double-quoted attributes, and writes tabs and line breaks as character
  references, which a parser would otherwise read back as spaces.
- Pass raw values: an existing entity is escaped again. These helpers do not validate XML characters.

## Errors

Every failure is `XrfError::Invalid`: malformed XML, nesting past the limit, a refused DTD, an unsupported encoding
label, or bytes that do not decode.

## Checks

Run `cargo test --locked -p xrf-xml` from the repository root.
