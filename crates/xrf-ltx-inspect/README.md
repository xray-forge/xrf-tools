# xrf-ltx-inspect

Turns an [xrf-ltx-project](../xrf-ltx-project/README.md) project into serializable records for config browsers:
inventory, structure, resolved fields, schema reports, source lines, and findings anchored to lines.

The records feed the editor's configs explorer and `xrf-cli ltx list`, `find` and `inspect`.

- Records serialize in camelCase and carry one-based source lines, so a consumer never computes a line number.
- The crate only reads: it selects no dialect, edits no file, and does not depend on `xrf-dltx`.

## Inspect a resolved root

```rust,no_run
use xrf_ltx_inspect::{LtxInventoryReader, LtxRootReader};
use xrf_ltx_project::LtxProject;

fn main() -> xrf_error::XrfResult {
  let project = LtxProject::open_at_path("gamedata/configs")?;
  let source = project.document_source();
  let inventory = LtxInventoryReader::new(&project, &source).read()?;

  println!("{} config files", inventory.files.len());

  let entry = project.config_path("system.ltx")?;
  let resolution = project.resolve_explained(&entry)?;
  let reader = LtxRootReader::new(entry.as_str(), project.get_dialect().get_name(), &resolution, &source);
  let index = reader.read_index()?;

  println!("{} sections under {}", index.sections.len(), index.entry);

  let sections = reader.read_sections(&["actor"])?;

  println!("{} requested sections returned", sections.len());

  let verification = project.verify_resolved(&entry, &resolution);
  let findings = reader.read_findings(&verification.findings)?;

  println!("{} findings", findings.len());

  Ok(())
}
```

## Choose a reader

| Reader                 | Answers                                                                                 |
| ---------------------- | --------------------------------------------------------------------------------------- |
| `LtxInventoryReader`   | Every config of a project: its mount, loose file or archive, includers and role         |
| `LtxRootReader`        | One resolved entry point: authored structure, resolved values, schema reports, findings |
| `LtxDeclarationReader` | Where a section or field is written, across every config                                |
| `LtxTextReader`        | Source lines, with no project or resolution needed                                      |

- Resolve with `LtxProject::resolve_explained` to get field origins; a plain resolution reports them as `Unrecorded`.
- Use the project's `document_source`, so archived and loose configs read the same way.
- Readers accept standard and DLTX resolutions alike, and any `LtxDocumentSource`, such as a map of strings in a test.

Each config has one role, the first that applies: `SchemaFile`, `Attachment` (a DLTX patch file), `EntryPoint`,
`Included`. A `SchemaFile` has no entry point, since schema files are read together and not resolved as configs.

## Read a root

Keep one `LtxRootReader` per root rather than one per request: it reads each declaring config only once.

| Method                | Returns                                                                          |
| --------------------- | -------------------------------------------------------------------------------- |
| `read_structure`      | A config as written, in the context of this root                                 |
| `read_index`          | Section names, parents, origins and field counts, in the dialect's section order |
| `read_sections`       | Named sections in the order asked, skipping names the root lacks, for paging     |
| `read_section_schema` | How a section measures against its schema, as verification judges it             |
| `read_findings`       | Verification findings placed on source lines                                     |
| `read_file_findings`  | One file's own problems, without verifying the root                              |
| `find_location`       | The file and line that write a section's value, an ancestor's when inherited     |

- `read_structure` takes the entry points that reach the config, from `LtxInventory::list_entry_points_of`. A file that
  does not parse is returned with its parse error, so a viewer can still open it.
- Pass `LtxProject::get_schemas` to `with_schemas` before `read_section_schema`. Without them, a schema that a section
  names is reported as undeclared.
- A schema report also carries the defaults and descriptions that the schema gives, those of single words included.
- Key a cached result by its entry point: a shared config can resolve differently under another root.

## Find where something is written

`LtxDeclarationReader::search` takes a query of an optional section, field and value:

- Section and field names match whole. Field names are case-sensitive; section names ignore case when
  `is_section_case_folded` is set, as both shipped dialects do because the game ignores it.
- Values match as case-sensitive substrings.
- A query naming only a section returns headers; one naming a field or value returns field lines.

Results are authored text with operation prefixes kept, and `is_patch` marks a patch. A field can be declared in several
places, and only a resolution says which wins. A config that does not parse goes into `unreadable`, and the search
continues.

`list_holding_entry_points` narrows the roots that can hold a section, so a caller resolves a few instead of all. It
returns `None` when an attachment could create the section, because the root an attachment patches is not recorded.

## Read source lines

```rust
use xrf_ltx_inspect::LtxTextReader;

fn main() {
  let text = LtxTextReader::read("actor.ltx", "[actor]\nhealth = 100\n");

  assert!(text.is_normalized);
  assert_eq!(text.lines.len(), 3);
}
```

- A final newline gives a trailing empty line, as editors count; joining an LF file's lines with `\n` reproduces it.
- `is_normalized` is true when the lines came through the parser, which empties whitespace-only lines. Text that does
  not parse is split on newlines instead, with `is_normalized` false.

## Findings

A finding is `xrf_ltx_project::LtxFinding` with a line beside its fields, serialized flat.

- `read_findings` places what `LtxProject::verify_resolved` found, dialect diagnostics included.
- `read_file_findings` reports a parse error, an include of a missing file or of a schema file, or keys before the
  first header of a config that also has sections (`RootKeys`).

## Checks

Run `cargo test --locked -p xrf-ltx-inspect`. The optional `typescript-bindings` feature derives `specta` types for the
frontend's generated bindings.
