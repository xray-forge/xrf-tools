# xrf-ltx

Parses, resolves and formats X-Ray LTX configs, including `#include`s, section inheritance, and section schemes.

LTX is the INI-like format of everything under `gamedata\configs`. A config is resolved from an entry point such as
`system.ltx`: includes are read in, and a section written `[child]:parent` copies the fields of its parents. This crate
resolves the standard (vanilla) rules; [xrf-dltx](../xrf-dltx/README.md) adds the extended engine's DLTX patch dialect
through the same `LtxDialect` trait.

The crate knows nothing of the VFS. [xrf-ltx-project](../xrf-ltx-project/README.md) reads a whole tree, archives
included, and verifies and formats it.

## Choose the representation

- `LtxDocument` is one file as written: statements with spans, for formatting or inspection. It performs no I/O and
  applies no dialect.
- `LtxSourceEditor` changes the text of one file: it sets and removes fields and adds sections, leaving every other
  line, comment and column as written. A line it writes must parse as what was asked, or the call changes nothing.
- `Ltx` and `Section` are a resolved config. Read it with `section`, `get_from`, `iter` and `len`; sections and fields
  keep their written order.
- `LtxResolution` is the result of resolving one root: the `Ltx`, field `provenance` when asked for, and the dialect's
  non-fatal `diagnostics`.
- `LtxDocumentSource` gives a dialect its documents. This crate implements it over the host filesystem, and
  `xrf-ltx-project` over a VFS search.

## Read one document

```rust
use xrf_ltx::Ltx;

fn main() -> xrf_error::XrfResult {
  let text = "[actor]\nhealth = 100\n";
  let config = Ltx::read_from_str(text)?;

  assert_eq!(config.get_from("actor", "health"), Some("100"));

  let document = Ltx::read_document_from_str_preserving_source(text)?;

  assert!(!document.get_source_lines().is_empty());

  Ok(())
}
```

- `read_from_str` resolves one document under standard rules; it does not load includes.
- `read_document_from_str` keeps statements and spans; the source-preserving variant also keeps the authored lines.
- `read_from_file_standard` reads a file on disk with its includes and inheritance, and `read_from_file_with_dialect`
  does so under a dialect you pass.

## Dialects

`LtxStandardDialect` and `DltxDialect` both resolve a root through any `LtxDocumentSource`, and read lines as the game
does:

- A comment starts at the first `;` or `//`, except inside the first pair of quotes on the line, so `x = "a;b"` keeps
  `"a;b"`.
- Section names ignore case: `[Weapon]` and `[weapon]` are the same section, so declaring both is an error, and
  `Ltx::section("WEAPON")` finds it.

## Format

- `Ltx::format_from_str` renders canonical text for one document. It fails, naming the line, rather than lose text that
  the canonical form has no place for, such as a word between `#include` and the file's name.
- `Ltx::is_formatted` checks whether bytes are already canonical.
- `Ltx::format_file` checks one file on disk and, when asked, rewrites it.

Canonical text uses CRLF line endings. It keeps spaces inside section brackets, since `[ base ]` and `[base]` are
different sections, and trims parent names after `:`.

Files are decoded as strict Windows-1251: a byte outside it is an error, not replaced.

## Schemes

A section opts into a scheme with a `$scheme` field, and scheme files (`scheme.ltx` and `*.scheme.ltx`) declare them.
`LtxSchemeParser::parse_from_source` reads a set of scheme files through any `LtxDocumentSource`, and `parse_from_ltx`
one already-resolved file. `xrf-ltx-project` checks a tree against them.

Both return `LtxSchemeDeclarations`: the schemes, and an `LtxSchemeError` for each defect, such as an unknown type, a
field declared twice or a scheme two files declare. A defect costs only its own declaration: a field of an invalid type
accepts any value. An entry point that cannot be read declares nothing, nor do the files it includes.

## Values and records

- `read_engine_bool`, `read_engine_float`, `scan_engine_float` and `read_engine_floats` read a value as the engine's
  `CInifile` does, malformed text included.
- `Condlist` parses the `{+info} value, otherwise` condition lists that logic fields are written in.
- `LtxValue` parses lists and records that nest: `{ bones = [head, neck], armor = 0.3 }`.
  - The engine has no such values, so a config keeps them as text. Only a reader that calls `LtxValue::parse` on a field
    gets them, which leaves original gamedata reading as before.
  - Commas in quotes, brackets or parentheses do not split. A text that itself starts with `[` or `{` takes quotes,
    which `LtxValue::quote_text` adds.
  - `to_items` reads a list with its brackets or without, and `Display` writes the value on one line.
- `LtxImportExport` binds a typed record to a section:
  - It reads through `LtxRead` and `LtxSectionRead`; `read_field` and `read_optional_field` parse strictly.
  - It writes through `LtxWrite` and `LtxSectionWrite`, which `Ltx` implements.
- `DirectoryImportExport` binds a part of a packed file to the files it unpacks into, in an `xrf_fs::UnpackedDirectory`.
- `LtxRecordReader` and `LtxRecordWriter` read and write a file of records section by section, without building a
  config, and give the same bytes and errors as one would.

## Errors

- Parsing, include resolution and inheritance fail at different stages, all as `XrfError`; text that does not parse
  is `Syntax`, placed at its line and column.
- A defect of a scheme file is an `LtxSchemeError` beside the schemes that could be read, not an error.
- A config that breaks a scheme is a finding, not an error.
- A document that parses need not resolve under the selected dialect.

## Checks

Run `cargo test --locked -p xrf-ltx` from the repository root.
