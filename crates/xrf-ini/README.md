# xrf-ini

Reads and writes INI files: `[section]` headers and `key = value` fields, kept in the order they were read or added.

It handles one file as it stands, so a file the SDK saved comes back byte for byte. For the game's LTX configs, with
includes, section parents, the DLTX dialect and whole config trees, use [xrf-ltx](../xrf-ltx/README.md).

## Read and write a plain file

```rust
use xrf_ini::IniFile;

fn main() -> xrf_error::XrfResult {
  let mut file = IniFile::read_from_str("[window]\nwidth = 800\n")?;

  assert_eq!(file.get_section_required("window")?.get_parsed::<u32>("width")?, 800);

  file.section_mut("window").set("height", "600");

  assert_eq!(file.write_to_string()?, "[window]\nwidth = 800\nheight = 600\n");

  Ok(())
}
```

`get_sections()` and `get_fields()` read a file and a section in order. They change only through `section_mut`,
`insert_section`, `set` and `remove`, which never add a second section of one name or a second field of one key.

## Formats

Conventions beyond sections and fields are settings of an `IniFormat`. Methods without an `_as` suffix use
`IniFormat::PLAIN`; a format crate builds its own, as [xray-editable-level](../xray-editable-level/README.md) does for
the Level Editor's files.

| Setting                  | `IniFormat::PLAIN` | Another format may take                   |
| ------------------------ | ------------------ | ----------------------------------------- |
| Encoding                 | UTF-8              | Windows-1251                              |
| Line end                 | `\n`               | `\r\n`                                    |
| Field layout             | `key = value`      | an indent and padded columns, trimmed     |
| Section end              | none               | a line of its own                         |
| Multi-line quoted values | no                 | yes, their lines kept as written          |
| Repeated key             | refused            | the last value, `get_overridden` the rest |
| Section and field order  | as given           | `strcmp` by name                          |

- In `key = 1 ; note` the value is `1 ; note`; only lines starting with `;` are comments.
- Section names keep their case: `[A]` and `[a]` are two sections.
- A line `= value` with no key is an error.

Values are written exactly as set.

## How lines are read

- `[name]` opens a section. Section parents (`[name]:parent`) are an LTX feature and are refused.
- A line with `=` is a field; key and value are trimmed at both ends, and quotes are kept.
- A line without `=` is a key with an empty value.
- Blank lines and lines starting with `;` are skipped.
- Both `\n` and `\r\n` are accepted; a multi-line value's line breaks become the format's line end.
- A byte order mark at the start of a file or bytes is skipped; `read_from_str` takes text without one.

## Errors

Reads refuse, naming the line:

- a section header with no `]`, or followed by anything but a `;` comment;
- a field before any section, or a field with no key;
- a repeated key, where the format refuses it;
- a section declared twice (`CInifile` treats this as fatal too);
- a quote still open at the end of the text.

Writes refuse what would not read back as itself:

- an empty or bracketed section name, or a section named twice;
- a key that is empty, padded, starts with `;` or `[`, holds `=` or a line break, or is set twice in its section;
- a value padded with whitespace;
- a line break in a value, unless inside a quoted string the format reads across lines;
- a value with an unclosed quote, where the format would read the next lines into it.

## Checks

Run `cargo test --locked -p xrf-ini` from the repository root.
