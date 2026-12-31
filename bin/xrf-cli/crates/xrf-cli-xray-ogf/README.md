# xrf-cli-xray-ogf

The `xray-ogf` commands of `xrf-cli`, for OGF visuals.

| Command              | Purpose                                           |
| -------------------- | ------------------------------------------------- |
| `info`               | Prints the contents of a visual                   |
| `patch-motion-refs`  | Rewrites the motion references of a visual        |
| `patch-texture-refs` | Renames one texture reference of a visual         |
| `verify`             | Checks a file or every visual under a directory   |
| `fix`                | Rewrites a file or every visual under a directory |

`verify` packs every visual as the renderer would and reports four checks: files that do not read, submeshes that are
malformed or unsupported, geometry well outside its declared bounds, and textures that are missing or unreadable.
Textures are searched in the visual's own tree, then in each `--root`, which may be an installation with archives. A
root that is not there, or has an archive that does not open, is an error, and nothing is checked.

`fix` rewrites visuals into well-formed bytes without changing anything the engine reads. It works in place, or into
`--dest` for a single file. `--dry-run` reports the changes without writing.

`xray-ogf` reads, writes and normalizes visuals, `xrf-visual` packs them for rendering, and `xrf-dds` reads textures.
This crate owns the arguments, the reports and both sweeps.

## Checks

Run `cargo test -p xrf-cli-xray-ogf` from the repository root.
