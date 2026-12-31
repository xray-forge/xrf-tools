# xrf-translation

Reads, edits, verifies and builds S.T.A.L.K.E.R. translations, as multilingual JSON sources and per-language XML string
tables.

The game shows text through string tables: XML files under `configs\text\<language>`, each mapping a string id to one
language's text. XRF authors the same text as JSON sources, one file per table holding every language, and builds the
string tables from them. The editor and [xrf-dialog](../xrf-dialog/README.md) resolve text through this crate.

## Source format

A JSON source maps each string id to language variants. A variant is a string, an array of lines, or `null`:

```json
{
  "greeting": {
    "eng": "Hello, stalker.",
    "ukr": null
  },
  "instructions": {
    "eng": ["Find the guide.", "Return before dark."]
  }
}
```

- An array becomes one line on build, joined by the literal `\n` the engine reads as a line break.
- A missing or `null` translation is not an empty string: the game shows the id itself.
- A source file is any `*.json` (any case). Reading one refuses a repeated id or language.

## Languages and code pages

The engine never decodes a string table: the font maps each byte to a glyph, and the language picks the font by a
prefix. A table is therefore written in its font's code page, and not every character can be saved in every language:

| Languages                  | Font prefix | Code page    |
| -------------------------- | ----------- | ------------ |
| `fra`, `ger`, `ita`, `spa` | `_west`     | Windows-1252 |
| `pol`                      | `_cent`     | Windows-1250 |
| `eng`, `rus`, `ukr`        | none        | Windows-1251 |

## Choose an operation

| Operation                                              | Reads                       | Does                                        |
| ------------------------------------------------------ | --------------------------- | ------------------------------------------- |
| `TranslationBuilder::build_roots`                      | JSON sources through roots  | Compiles game string tables                 |
| `TranslationVerifier::verify_roots`                    | JSON sources through roots  | Lists missing text and what the game breaks |
| `TranslationParser::parse`                             | XML tables through roots    | Imports one language into JSON sources      |
| `TranslationInitializer::initialize`                   | JSON sources on a host path | Adds `null` for missing languages           |
| `TranslationFormatter::check_format`                   | JSON sources on host paths  | Reports noncanonical files; `format` fixes  |
| `TranslationSourceReader`, `TranslationGamedataReader` | Either layout through roots | Describe a project, with findings           |
| `TranslationEditor`                                    | One file of either kind     | Saves edits in place or as a transaction    |
| `TranslationTable::read_in`                            | One language's XML tables   | Looks up a game text by its id              |

- Each roots-based operation has an `_in` twin (`build_roots_in`, `verify_roots_in`, `parse_in`, the readers' `read_in`)
  taking an `XraySearch` you already opened. `build_file` and `verify_file` take one host file.
- Options carry a `JobHandle` for progress and cancellation. A cancelled run returns `Ok` with `JobOutcome::Cancelled`,
  so check the outcome before reporting a run as complete.
- The runs print nothing. Each sends `TranslationEvent`s to its options' `listener`;
  `TranslationRunPrinter::new_listener` prints them, and `print_format_result` prints a format run's totals.

## Build game string tables

```rust,no_run
use xrf_translation::{TranslationBuildOptions, TranslationBuilder, TranslationLanguage};
use xrf_vfs::{XrayMountMode, XrayRoots};

fn main() -> xrf_error::XrfResult {
  let roots = XrayRoots::one("sources".into(), XrayMountMode::Directory);
  let options = TranslationBuildOptions {
    job: Default::default(),
    listener: None,
    is_sorted: true,
    output_directory: "output/text".into(),
    language: TranslationLanguage::English,
    link_policy: Default::default(),
    is_forced: false,
  };

  let result = TranslationBuilder::build_roots(&roots, Some("translations"), &options)?;

  println!(
    "{} sources, {} tables; {:?}",
    result.sources, result.files, result.outcome
  );

  Ok(())
}
```

This reads sources below `sources/translations` and writes `output/text/eng/<source name>.xml` for each.

- Tables are written flat, whatever directory a source sits in: `CStringTable::Init` opens each table by bare name, so a
  nested one would stop the game with "Can't find specified xml file".
- `TranslationLanguage::All` builds every supported language.
- `is_forced` replaces existing tables; otherwise one stops the build before it writes any.
- `is_sorted` orders entries naturally by id, as a formatted source does; otherwise they keep the source's order.
- Missing translations build to the id itself, so run the verifier to learn whether every string is translated.

A build refuses output inside its source roots, and two sources that would write one table, such as two of one name in
different directories. It fails, naming the entry, on a value the language's code page cannot hold and on a line over
4094 bytes, which the game's XML reader cannot load.

Tables are put in place together at the end, so a failed build changes none. A cancelled build puts in place those it
finished.

## Verify

`TranslationVerifyResult::to_report` holds two checks:

- **`translations`** (completeness): every id a requested language has no text for, always counted and listed when
  `is_detailed`. These are warnings, which only a strict run fails on.
- **`translations.engine`**: what the game would refuse or show wrong, listed in `engine_findings`. Any of them fails
  the run:

| Rule                                  | Meaning                                                                 |
| ------------------------------------- | ----------------------------------------------------------------------- |
| `translations.unencodable`            | A character the language's code page lacks                              |
| `translations.overlong`               | A line past the XML reader's limit                                      |
| `translations.duplicate-across-files` | An id two sources define; the winner depends on the engine's load order |
| `translations.collision`              | Two sources that build to one table                                     |

## Import

`TranslationParser::parse` imports one language, never `All`, from game string tables.

- Without a prefix it looks in `configs\text` when the roots have it, and enters the language's directory there.
- Existing text that differs is kept unless `is_overwrite`. `is_dry_run` reports the changes without writing.
- A scope without tables, or with directories of other languages, is an error.
- An unreadable table becomes a finding, so check `get_status` and `get_findings` even when the call returns `Ok`.

## Initialize, format and edit

- `TranslationInitializer` adds `null` entries for missing languages and rewrites only a source that gained one.
- `TranslationFormatter` writes the canonical form: ids and languages in natural order, two-space indentation, a
  trailing newline, and the file's own line endings unless the options name others.
- `TranslationEditor` applies `TranslationEdit::Set` or `Remove` to one language. `apply_edits` rewrites a host file,
  `render_edits` returns the edited bytes, and `build_save_transaction` gathers the edits of several files into one
  `XrayTransaction`, whose commit refuses an archived copy.
- An XML edit that adds a line the game refuses is refused; a long line already in the file is not.
  `TranslationProjectDescriptor::find_unwritable` says why a value cannot be written in a language.

## Read a project

| Reader                      | Mode       | Reads                               |
| --------------------------- | ---------- | ----------------------------------- |
| `TranslationSourceReader`   | `Source`   | JSON under `translations`           |
| `TranslationGamedataReader` | `Gamedata` | XML under `configs\text\<language>` |

- Both report unreadable files and duplicate ids as findings and keep reading. The gamedata reader also reports an
  unknown language directory, and a table nested below a language directory, whose strings the game never loads.
- Each language's copy of a file has a logical path and, when loose, a physical path. The physical path is for display;
  without one the copy is archived and cannot be edited.
- `TranslationProjectMode::detect` suggests a layout; the caller still chooses.

A game table's encoding is that of a byte order mark, else of its language directory when XRF knows the language, else
of the file's declaration, else Windows-1251. The declaration comes late because no engine reads it and shipped tables
contradict it. UTF-16 is refused. An edit keeps the file's encoding and byte order mark.

## Checks

Run `cargo test --locked -p xrf-translation` from the repository root. The optional `typescript-bindings` feature
derives `specta` types for the frontend's generated bindings.
