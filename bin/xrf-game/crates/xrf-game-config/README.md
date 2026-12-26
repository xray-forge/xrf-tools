# xrf-game-config

The one way game systems read a tree's configs. Each system has a typed reader per section, and every value either
parses or becomes an issue saying where it failed; nothing falls back silently. Systems expose a `read` over a
`ConfigReader` or `ConfigFile` and never import `xrf-ltx` or a parser of their own. Condlists are parsed here too.

## Parts

- **`ConfigSource`** provides configs. It resolves `system.ltx` once and reads other files by path under `configs`.
  `read_text` reads text held outside the tree and resolves its includes like a config's. The game reads the tree;
  tests use text. A missing file is `XrfError::NotFound`. `read_first` takes the first of several places a file may
  live, and a broken file stops the search instead of being skipped.
- **`ConfigFile`** is one config, shared or plain text such as custom data. `read_section` reads a section if present;
  `require_section` records an issue when it is missing.
- **`SectionNames`** matches a definition's name, which writes a dot as an underscore, to the section it is for.
- **`SectionDefinitionCheck`** warns, once for all of them, of sections of one kind that no definition is for.
- **`ConfigReader`** reads a section's keys as numbers (`f32`, `u32`), flags (`on`, `yes`, `true`, `1` and their
  opposites), text, three-number vectors and condlists. It also reads name lists (`read_names`), keys in engine order
  (`get_keys`), and all keys as one type (`read_all`).
- **`ConfigIssues`** collects every issue, formatted `file [section] key: message`, in order. Reading never stops at the
  first issue. Each has a `Severity`: a failure (`push_key`, `push_issue`) is a value the game cannot read or use, a
  warning (`push_key_warning`) one that reads and that the game does nothing or less with.
- **`ConfigIssueLog`** logs a read's issues under the reader's log target. `warn` logs them as warnings, capped at
  `LOGGED` lines and a count of the rest, so a broken tree cannot flood the log; `log` does so for the failures alone and
  leaves the warnings to the debug level.

## Defaults

The reader follows X-Ray:

| X-Ray reads the key                                      | Use                     | A missing key      |
| -------------------------------------------------------- | ----------------------- | ------------------ |
| Only when present (`READ_IF_EXISTS`, `line_exist`)       | `read`, `read_or`       | Takes its default. |
| Always (`r_float` and similar, which abort when missing) | `require`, `require_or` | Is an issue.       |

A key of the wrong type is always an issue. Where X-Ray would abort, the game logs the issue and continues with the
owning system's default; the `validate-configs` verb refuses the configs instead.

## Checks

Run `cargo test --locked -p xrf-game-config` from the repository root.
