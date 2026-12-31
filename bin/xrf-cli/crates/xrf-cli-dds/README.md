# xrf-cli-dds

The `dds` commands of `xrf-cli`, for DDS textures.

| Command     | Purpose                                                   |
| ----------- | --------------------------------------------------------- |
| `convert`   | Makes a DDS file from a picture or another DDS file       |
| `crop`      | Cuts a region into a new file                             |
| `info`      | Prints the format, size and mip levels of a file          |
| `make-bump` | Generates the `_bump` and `_bump#` pair from a height map |

`convert` and `make-bump` also report whether each renderer supports the written format, or that it is unverified.

No command replaces a file without `--force`.

`xrf-dds` decodes and encodes textures, `xrf-image` reads pictures, and `xrf-texture` crops textures and generates
bumps. This crate owns the arguments and the reports.

## Checks

Run `cargo test -p xrf-cli-dds` from the repository root.
