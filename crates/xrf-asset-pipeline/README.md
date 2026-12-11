# xrf-asset-pipeline

Turns a whole gamedata into rawdata, the tree people edit, and compiles it back into the gamedata the game loads. It
owns the rules saying which file becomes which, the records both trees keep, and the comparison of two gamedata trees.
The crates converting one kind of asset, such as `xrf-object-rawdata`, know nothing of it.

## Operations

- `GamedataDecompiler::decompile_opt` writes rawdata from anything `xrf-vfs` mounts, an installation's archives
  included. Run again into the same tree, it never loses work: a file changed since the last run is left alone where the
  gamedata gives what it gave then, and refused by name where it gives something else, until that one file is forced.
  The files of one directory are written all or none.
- `GamedataCompiler::compile_opt` compiles the tree into gamedata and writes only the files whose bytes changed.
- `GamedataComparer::compare_opt` holds one gamedata to another: an unchanged decompile compiles back into the gamedata
  it came from. Files are compared byte for byte, and a model whose bytes differ by what the engine reads of it
  (`xrf-object-rawdata`'s `ObjectVerifier`). Models found alike are counted apart from identical files, and one that
  differs names how.

A file neither tree can account for is a finding, never a guess. It is refused with its reason, or named as an orphan
where a tree holds it and the other side does not give it. A run with findings still writes every other file.

## Rules

A unit is the least that is converted at once: one file of the gamedata, with the files of rawdata it is compiled from.
Every file of either tree belongs to one unit, told by its path alone.

| Rule        | Gamedata                            | Rawdata                                                                     |
| ----------- | ----------------------------------- | --------------------------------------------------------------------------- |
| `kept`      | Any other file                      | The same file                                                               |
| `model`     | `meshes/**/*.ogf`, `meshes/**/*.dm` | `objects/**/*.object`, `objects/**/*.dm.object`, each with its sidecar      |
| `particles` | `particles.xr`                      | The directory `particles.xr/`: `effects.ltx`, `groups.ltx` and `header.ltx` |
| `spawn`     | `*.spawn`                           | A directory named as the file, as `spawn unpack` writes it                  |

- A directory takes the name of the file it is compiled into, which no gamedata can hold beside that file.
- A model becomes the object the SDK's editors open, where the SDK keeps it, with the `.xrf.json` sidecar a compile back
  follows. An object without a sidecar is an authored one, compiled as the Actor Editor exports it.
- The decompile packs each file's sources back before it writes them. A file that would not come back is kept as it is
  and named with the reason, so a round trip holds whatever the file: a particle library no SDK saved last, a model of a
  kind no object exports to. A model comes back when the engine reads the same of it, any other file byte for byte.
- The detail levels of a progressive model are not kept: a compile builds its own from the whole mesh. Where none is
  worth its faces the model is drawn whole at any distance, which a comparison counts and calls no difference.
- A file its rule does not read is refused, and so is a stray file in a file's directory, or a sidecar without its
  object.
- A tree holding a file in one form refuses the other until the first is deleted: nothing is ever deleted for it.

Other SDK sources (`.level`, `.part`, and the objects of `objects/levels/`) have no rule and are refused, so that a tree
never carries them as game files. So are two loose files whose names differ only in case, which the game reads as one.
Models outside `meshes/`, such as a level's breakables, are kept.

Names starting with `.git`, a readme or licence at the root, `.idea` and `.DS_Store` belong to the repository, the
editor or the host a tree is kept with. They are neither listed nor compared. New files take the engine's lowercase
names; a file already in a tree keeps the spelling it has.

## Records

| File               | Written by | Holds                                                                                  |
| ------------------ | ---------- | -------------------------------------------------------------------------------------- |
| `rawdata.xrf.json` | Decompile  | The tool version, what was excluded, and the SHA-256 of each file as it was decompiled |
| `build.xrf.json`   | Compile    | The tool version, and for each unit its rule's version and the files it read and wrote |

Both results count the files written and unchanged by rule. Each record is written last and marks its tree: both
operations refuse to write into a directory that holds files but no record of theirs. Entries are sorted, one to a line,
so a commit shows which files changed. Both operations refuse a rawdata record of a later version, rather than ignore
what it adds.

## Checks

Run `cargo test -p xrf-asset-pipeline` from the repository root. The tests generate their own trees.
