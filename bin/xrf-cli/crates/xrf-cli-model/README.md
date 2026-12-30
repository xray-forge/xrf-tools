# xrf-cli-model

The `model` commands of `xrf-cli`, for glTF models.

| Command       | Purpose                                                                          |
| ------------- | -------------------------------------------------------------------------------- |
| `import-xray` | Turns X-Ray models and motion banks into glTF files, with the textures they name |

`import-xray` writes a tree of its own: a model at `meshes/<path>.glb` and its textures under `textures/`. It takes one
OGF or OMF, or a directory of them, all from one game data tree. Textures, and the skeletons that motions move, are
looked for in that tree, then in each `--root`. A motion bank of over 100 motions becomes a directory of files.

Sources that sit in no tree go under `meshes/` as they lie below the input. One that cannot be imported is reported and
the others are still written.

A motion bank that would be written over a model or another bank, such as `door.omf` beside `door.ogf`, is reported and
left out.

Unforced, the run writes nothing when a model or a file of clips is already there, or a texture that differs from the
one to copy. With `--force` it replaces them, and removes the files an earlier import wrote for a bank that is now split
otherwise. A file saved by an editor since is not removed.

[xrf-model-xray-import](../../../../crates/xrf-model-xray-import/README.md) converts models and motions. This
crate owns the arguments, the sweep, what it writes and the report.

## Checks

Run `cargo test -p xrf-cli-model` from the repository root.
