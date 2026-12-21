# xrf-character

Reads S.T.A.L.K.E.R. NPC profiles and specific characters: who an NPC spawns as, its model, community, rank,
reputation and dialogs. `xrf-dialog` reads talk partners through it, and the native game picks stalker characters from
it.

Both kinds of file live under `configs\gameplay` and are listed in `system.ltx` under `[profiles]`:

- `files` lists the profile lists (`npc_profile*.xml`). Each `character` element is a profile: a pinned
  `specific_character`, or a `class` with optional `rank` and `reputation` to pick one by.
- `specific_characters_files` lists the character descriptions (`character_desc*.xml`). Each `specific_character`
  element has a `class`, `community`, `visual`, `rank`, `reputation`, dialogs, and the `no_random` and `team_default`
  flags.

## Read a tree's characters

```rust
use xrf_character::{CharacterFinding, CharacterListedFiles, Characters};
use xrf_ltx::Ltx;
use xrf_vfs::XraySearch;

/// Reads the characters a resolved `system.ltx` lists from a mounted tree.
fn read_characters(search: &XraySearch, system: &Ltx) -> (Characters, Vec<CharacterFinding>) {
  let files: CharacterListedFiles = CharacterListedFiles::from_system_ltx(system).unwrap_or_default();
  let mut characters: Characters = Characters::default();
  let findings: Vec<CharacterFinding> = characters.read_listed(search, r"configs\gameplay", &files);

  (characters, findings)
}
```

- Files are read with `#include` lines expanded relative to `configs` (`$game_config$`). `read_listed` reads each
  shared include once, which matters for the extended tree, where most characters include a shared part under
  `gameplay\profiles`. `read_file` reads one file, and `read_bytes` reads one from bytes with a caller-provided include
  reader.
- The first declaration of an id wins, as in the engine, and characters keep that read order, which is the order the
  engine picks in.
- `rank` and `reputation` read as a `CharacterRange`: ordered `min` and `max` attributes when both exist, otherwise the
  element text as a single value. The extended engine accepts either form; the vanilla engine reads only the text.
- `resolve_profile` returns every character a profile may pick, and `is_profile_resolvable` says whether the engine
  can spawn an NPC of it.

## Findings

Content never fails a read. Unreadable files, listed files missing from the tree, and repeated ids each become a
`CharacterFinding` with a `CharacterFindingKind`, and reading continues.

## Checks

Run `cargo test --locked -p xrf-character` from the repository root.
