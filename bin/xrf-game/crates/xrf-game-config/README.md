# xrf-game-config

The single way game systems read a tree's configs: a typed reader per section, where every value either parses or
becomes an issue naming where it failed, never a silent fallback. Systems expose `read` over a `ConfigReader` or a
`ConfigFile` and import neither `xrf-ltx` nor their own parser. Condlists are read here too (`Condlist` and its parts).

- `ConfigSource` provides configs from game start: `system.ltx`, resolved once, and other configs by path under
  `configs`. The game's `GameConfigs` reads the tree in its dialect; tests use text. A missing config is
  `XrfError::NotFound`, so `read_first` reads one trees keep in different places from the first held, and a broken one
  ends the search rather than hiding behind a missing one.
- `ConfigFile` is one config, either a shared resolution or plain text such as custom data. `read_section` reads a
  section if present; `require_section` records an issue when a needed one is missing.
- `ConfigReader` reads a section's keys as `ConfigValue`s: numbers (`f32`, `u32`), flags (`on`, `yes`, `true`, `1` and
  opposites), text, three-number vectors and condlists. It also reads name lists (`read_names`, as
  `utils.parse_names`), keys in engine order (`get_keys`, sorted like `CInifile`), and every key as one type
  (`read_all`).
- `ConfigIssues` collects every `ConfigIssue` (`file [section] key: message`) in order for the game to log. Reads never
  stop at the first issue.

## Default policy

This follows X-Ray:

- Keys X-Ray reads only when present (`READ_IF_EXISTS`, `line_exist`) use `read` or `read_or`, and a missing key takes
  its default silently.
- Keys X-Ray reads unconditionally (`r_float` and the rest, which abort when missing) use `require` or `require_or`, and
  a missing key is an issue.
- A present key of the wrong type is always an issue.

Where X-Ray would abort, the game logs the issue and continues with the reader's default, which its owner documents as
Call of Pripyat's or Anomaly's value.

## Checks

Run `cargo test --locked -p xrf-game-config` from the repository root.
