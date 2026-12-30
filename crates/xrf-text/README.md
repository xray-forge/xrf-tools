# xrf-text

Text handling shared by the workspace: code pages, line endings, natural order, masks, small value lists, typo
suggestions and values as comparable rows. It depends only on `xrf-error` among XRF crates, so any crate can use it.

```rust
use xrf_text::{LineEndings, natural_cmp};

let source: &str = "first\r\nsecond\r\n";

assert_eq!(LineEndings::detect(source.as_bytes()), Some(LineEndings::Crlf));
assert_eq!(LineEndings::normalize(source), "first\nsecond\n");
assert_eq!(LineEndings::Crlf.apply("first\n"), "first\r\n");

let mut names: [&str; 3] = ["item10", "item2", "item1"];

names.sort_by(|left, right| natural_cmp(left, right));
assert_eq!(names, ["item1", "item2", "item10"]);
```

## Line endings

- `LineEndings::detect` returns the more frequent of LF and CRLF (LF on a tie), or `None` with neither. It ignores bare
  CR.
- `LineEndings::normalize` turns CRLF and bare CR into LF.
- `apply` rewrites every break as the ending it is called on, and adds no final one.
- `LineEndings` parses exactly `lf` and `crlf`.

## Edit distance

- `EditDistance::find_closest` returns the name a misspelt one most likely meant, or `None` when none is near: one edit
  for a name of four letters or fewer, else two.
- `EditDistance::measure` counts the edits, two swapped neighbours as one.

## Masks

`Wildcard::matches` tells whether a mask fits the whole of a text: `*` stands for any characters or none, `?` for one.
That is how the engine matches file names. Case and separators are the caller's: fold both sides first, or match one
name of a path at a time.

## Value rows

`ValueRows::list` writes a value as sorted rows, one for each number, text or flag inside it by its path
(`shapes["dog"].mass = 40.0`), so two values compare line by line whatever order a hash map holds them in. Names are
those the value's `Serialize` declares, so renaming a type changes no row. Unlike JSON, it can write an infinite number.

## Natural order

`natural_cmp` orders identifiers as rustfmt does under `style_edition = "2024"`:

- digit runs compare as numbers (`a2` before `a10`);
- an equal number spelled longer sorts first (`a00` before `a0`);
- `_` sorts before every other character.

## Encodings

The encoding always comes from the format, never from guessing. Game text is Windows-1251.

- `XrayEncoding` is one of `WINDOWS_1251`, `WINDOWS_1250`, `WINDOWS_1252` and `UTF_8`.
- `decode` reads a document and honours a byte order mark; `decode_field` reads a string inside a binary format and
  looks for none; `encode` writes. Each returns `InvalidData` rather than substituting characters; `encode_lossy` and
  `can_encode` serve a writer that reports what a code page lacks.
- `encode_owned` and `read_to_string` keep an ASCII buffer instead of copying it.
- `UrlBase64` encodes and decodes the URL-safe alphabet without padding.

```rust
use xrf_text::XrayEncoding;

let bytes: Vec<u8> = XrayEncoding::WINDOWS_1251.encode("мова").unwrap();

assert_eq!(XrayEncoding::WINDOWS_1251.decode(&bytes).unwrap(), "мова");
```

## Parsing

- `read_engine_integer` reads an integer as the engine's `atoi` does: the longest leading integer, or zero, saturated to
  `i32`.
- `vector_from_string(_sized)` parse comma-separated lists.
- `format_camel_case` turns a snake or kebab name into a JavaScript identifier.

## Checks

Run `cargo test --locked -p xrf-text`; `cargo bench -p xrf-text --bench text` times encodings, line endings, natural
order and the parsers.
