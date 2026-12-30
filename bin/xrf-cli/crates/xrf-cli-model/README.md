# xrf-cli-model

The `model` commands of `xrf-cli`, for glTF models.

| Command       | Purpose                                                                                   |
| ------------- | ----------------------------------------------------------------------------------------- |
| `import-xray` | Turns X-Ray models and motion banks into glTF files with definitions, and copies textures |

`import-xray` writes a tree of its own: a model at `meshes/<path>.glb` and its textures under `textures/`. It takes one
OGF or OMF, or a directory of them, all from one game data tree. Textures, the motion banks that a model plays and the
skeletons that motions move are looked for in that tree, then in each `--root`. A motion bank of over 100 motions
becomes a directory of files.

Beside each `.glb` stands an `.ltx` of the same name: a model's rig and clip sets, or how each clip of a bank plays. The
rig that several models of one run share is in the file of the first by path, so a model imported alone has its own. A
model's user data goes to `<name>.user_data.ini`, in UTF-8.

Definitions are named by the path, in lowercase letters, digits, `_` and `-`. Of two files whose names come out equal,
such as `gun 1.ogf` and `gun_1.ogf`, the second is reported and left out.

Sources that sit in no tree go under `meshes/` as they lie below the input. One that cannot be imported is reported and
the others are still written.

A motion bank that would be written over a model or another bank, such as `door.omf` beside `door.ogf`, is reported and
left out.

Unforced, the run writes nothing when a model, a file of clips or a text of theirs is already there, or a texture that
differs from the one to copy. With `--force` it replaces them. It also removes the files,
each with its `.ltx`, that an earlier import wrote for a bank that is now split otherwise, and the user data of a model
that has none now. A `.glb` saved by an editor since is not removed, nor is its `.ltx`. A forced run does not look for
changes made to an `.ltx` or to user data, so commit them first.

X-Ray keeps a list of partitions in `<model>.ltx`, where the definitions go. The run stops rather than replace one, even
forced, so write to a directory apart from the game's.

[xrf-model-xray-import](../../../../crates/xrf-model-xray-import/README.md) converts models and motions. This
crate owns the arguments, the sweep, what it writes and the report.

## Checks

Run `cargo test -p xrf-cli-model` from the repository root.
