# xrf-cli-xray-thm

The `xray-thm` commands of `xrf-cli`, for THM thumbnails. All but `info` work on texture descriptors only.

| Command          | Purpose                                                                               |
| ---------------- | ------------------------------------------------------------------------------------- |
| `info`           | Prints every field of a texture, object, group or sound thumbnail, by the SDK's names |
| `write`          | Writes a descriptor for a DDS file, with the SDK's defaults for a new file            |
| `set-field`      | Sets the given fields in place and keeps every other byte                             |
| `patch-bump`     | Changes the bump texture of a descriptor, or clears it                                |
| `bump-alignment` | Reports whether each texture's bump belongs to its diffuse                            |

`bump-alignment` measures every texture set whose descriptor declares a bump. Mismatches are counted and do not fail the
command.

`xray-thm` reads and writes descriptors, `xray-texture-build` starts one from a DDS file, `xrf-dds` decodes textures,
`xrf-material-xray-import` finds textures as the renderer does, and `xrf-texture` measures how closely a bump follows
its diffuse. This crate owns the arguments, the reports and the `bump-alignment` survey.

## Checks

Run `cargo test -p xrf-cli-xray-thm` from the repository root.
