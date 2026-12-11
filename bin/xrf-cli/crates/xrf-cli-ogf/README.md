# xrf-cli-ogf

The `ogf` commands of `xrf-cli`, over OGF visuals: `info` prints what a visual holds, `patch-motion-refs` rewrites its
motion references, `patch-texture-refs` renames one texture reference, and `verify` and `fix` sweep a file or a tree.
Reading, writing and normalizing visuals are `xrf-ogf`'s work, packing them for rendering `xrf-visual`'s, and reading
textures `xrf-dds`'s. This crate owns the arguments, the reports and both sweeps:

- The `verify` sweep packs every visual the way the renderer would and reports four checks: files that would not read,
  submeshes the packer finds malformed or does not support, geometry well outside its declared bounds, and textures
  that are missing or unreadable in the layered roots behind the visual's tree.
- The `fix` sweep rewrites visuals into well-formed bytes without changing anything the engine reads. It works in place,
  or into `--dest` for a single file, and with `--dry-run` reports what it would change without writing.

## Layout

- `ogf_group.rs`: `OgfGroup`, the domain as the binary registers it.
- One directory per command (`fix/`, `info/`, `patch_motion_refs/`, `patch_texture_refs/`, `verify/`), each holding
  `command.rs` and, where the command defines its own result, `report.rs` with its nested shapes.
- `verify/` also holds `OgfVerifier` with its result and statistics, and the texture resolver it looks textures up
  through.
- `fix/` also holds `OgfFixer` and the outcome of each visual it touched.

## Checks

Run `cargo test -p xrf-cli-ogf` from the repository root.
