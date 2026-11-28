# xrf-character

Reads S.T.A.L.K.E.R. NPC profiles and specific characters: who an NPC is spawned as, the model it is drawn with, its
community, rank and reputation, and the dialogs it offers. `xrf-dialog` reads its talk partners through it, and the
native game picks a stalker's character from it.

Both live under `configs\gameplay`, in the files `system.ltx` lists under `[profiles]`:

- `files` names the profile lists (`npc_profile*.xml`), each `character` a profile: a pinned `specific_character`, or a
  `class` with an optional `rank` and `reputation` to pick one by.
- `specific_characters_files` names the character descriptions (`character_desc*.xml`), each `specific_character` one
  character: its `class`, `community`, `visual`, `rank`, `reputation`, dialogs, and the `no_random` and `team_default`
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

- Files are read with their `#include` lines expanded relative to `configs`, the engine's `$game_config$`. Anomaly
  writes most characters' class, community, rank and reputation in a shared part under `gameplay\profiles`, which
  `read_listed` reads from the tree once however many characters include it (Anomaly's 1,797 characters read in about
  0.18 s so, against 1.6 s reading a part for each). `read_file` reads one file; `read_bytes` reads one from its bytes,
  each include through a reader the caller gives.
- The first declaration of an id is kept, as the engine's id index keeps it, and characters stand in that read order,
  which is the engine's character index order a pick walks.
- A `rank` or `reputation` reads as a `CharacterRange`: both `min` and `max` attributes, ordered, or else the element's
  text as one value. The extended engine reads a character's either way; the vanilla engine reads only the text.
- `resolve_profile` answers every character a profile may pick, and `is_profile_resolvable` whether the engine can
  spawn an NPC of it at all.

## Findings

Reading never fails on content. A file that does not open or parse, a listed file the tree does not hold, and an id
declared again each become a `CharacterFinding` with its `CharacterFindingKind`, and reading goes on.

## Checks

Run `cargo test --locked -p xrf-character` from the repository root.
