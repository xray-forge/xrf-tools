# xrf-cli-model

The `model` commands of `xrf-cli`, for glTF models.

| Command       | Purpose                                                        |
| ------------- | -------------------------------------------------------------- |
| `import-xray` | Turns X-Ray models into glTF ones, with the textures they name |

`import-xray` writes a tree of its own: a model at `meshes/<path>.glb` and its textures under `textures/`. It takes one
OGF or a directory of them, all from one game data tree, and looks for textures in that tree, then in each `--root`.
Models that sit in no tree go under `meshes/` as they lie below the input. A model that cannot be imported is reported
and the others are still written.

Unforced, the run writes nothing when a model is already there, or a texture that differs from the one to copy.

[xrf-model-xray-import](../../../../crates/xrf-model-xray-import/README.md) converts a model. This crate owns the
arguments, the sweep, what it writes and the report.

## Checks

Run `cargo test -p xrf-cli-model` from the repository root.
