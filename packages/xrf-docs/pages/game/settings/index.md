# Settings

A setting is written by its path:

- in the settings file;
- in the [console](../console/index.md), as `view.shadows.resolution 2048`; the path alone shows its value;
- on the command line, as [`--set view.shadows.resolution=2048`](../command-line/shared-options.md#set).

A number past its bounds is held to the nearest one. The values of a list are separated by commas. A flag may also be
`on`, `off`, `yes`, `no`, `1` or `0`.

<!-- @reference -->
