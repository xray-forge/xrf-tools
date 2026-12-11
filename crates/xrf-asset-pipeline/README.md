# xrf-asset-pipeline

Turns a whole gamedata into rawdata, the tree people edit, and compiles it back into the gamedata the game loads. It owns
the rules saying which file becomes which, the records both trees keep, and the comparison of two gamedata trees. The
crates converting one kind of asset, such as `xrf-object-rawdata`, know nothing of it.

## Operations

- `GamedataDecompiler::decompile_opt` writes rawdata from anything `xrf-vfs` mounts, an installation's archives included.
  Run again into the same tree, it never loses work: a file changed since the last run is left alone where the gamedata
  gives what it gave then, and refused by name where it gives something else, until that one file is forced.
- `GamedataCompiler::compile_opt` compiles the tree into gamedata and writes only the files whose bytes changed.
- `GamedataComparer::compare_opt` holds one gamedata to another, byte for byte: an unchanged decompile compiles back into the
  gamedata it came from.

A file neither tree can account for is a finding, never a guess. It is refused with its reason, or named as an orphan
where a tree holds it and the other side does not give it. A run with findings still writes every other file.

## Rules

`AssetRule::claim` gives each file exactly one rule, by its name alone. `Kept`, the only one so far, has the same file on
both sides. SDK sources (`.object`, `.level`, `.part`) have no rule and are refused, so that a tree never carries them as
game files. So are two loose files whose names differ only in case, which the game reads as one.

Names starting with `.git`, a readme or licence at the root, `.idea` and `.DS_Store` belong to the repository, the
editor or the host a tree is kept with. They are neither listed nor compared. New files take the engine's lowercase names; a file already in a tree keeps the spelling it
has.

## Records

| File               | Written by | Holds                                                                                  |
| ------------------ | ---------- | -------------------------------------------------------------------------------------- |
| `rawdata.xrf.json` | Decompile  | The tool version, what was excluded, and the SHA-256 of each file as it was decompiled |
| `build.xrf.json`   | Compile    | The tool version, and for each unit its rule's version and the files it read and wrote |

Each is written last and marks its tree: both operations refuse to write into a folder that holds files but no record of
theirs. Entries are sorted, one to a line, so a commit shows which files changed. Both operations refuse a rawdata record of a
later version, rather than ignore what it adds.

## Checks

Run `cargo test -p xrf-asset-pipeline` from the repository root. The tests generate their own trees.
